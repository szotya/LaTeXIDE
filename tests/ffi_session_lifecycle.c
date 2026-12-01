/* External normal C ABI observations only. No internal accept/read/dispatch claim. */
#define _DARWIN_C_SOURCE 1
#define _POSIX_C_SOURCE 200809L

#include "latexide_core.h"

#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <poll.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/time.h>
#include <sys/un.h>
#include <time.h>
#include <unistd.h>

_Static_assert(LATEXIDE_ABI_VERSION == 1, "public ABI v1");

enum { DESCRIPTOR_LIMIT = 65536, REPLY_LIMIT = 65536, TERMINAL_WAIT_MS = 2000 };

static const char *failure_stage = "startup";

static uint64_t monotonic_ns(void) {
    struct timespec value;
    if (clock_gettime(CLOCK_MONOTONIC, &value) != 0) return 0;
    return (uint64_t)value.tv_sec * 1000000000ull + (uint64_t)value.tv_nsec;
}

static int default_sigpipe(void) {
    struct sigaction action;
    return sigaction(SIGPIPE, NULL, &action) == 0 && action.sa_handler == SIG_DFL;
}

static void secure_zero(void *pointer, size_t length) {
    volatile unsigned char *bytes = (volatile unsigned char *)pointer;
    while (length-- != 0) *bytes++ = 0;
}

static int is_lower_hex(const char *value, size_t length) {
    for (size_t index = 0; index < length; ++index) {
        const char byte = value[index];
        if (!((byte >= '0' && byte <= '9') || (byte >= 'a' && byte <= 'f'))) return 0;
    }
    return 1;
}

static int extract_json_string(const char *json, const char *key, char *output, size_t capacity) {
    char marker[96];
    const int marker_length = snprintf(marker, sizeof(marker), "\"%s\":\"", key);
    if (marker_length <= 0 || (size_t)marker_length >= sizeof(marker)) return -1;
    const char *cursor = strstr(json, marker);
    if (cursor == NULL) return -1;
    cursor += marker_length;
    size_t used = 0;
    while (*cursor != '\0' && *cursor != '"') {
        unsigned char byte = (unsigned char)*cursor++;
        if (byte == '\\') {
            const char escaped = *cursor++;
            if (escaped == '\\' || escaped == '"' || escaped == '/') byte = (unsigned char)escaped;
            else if (escaped == 'b') byte = '\b';
            else if (escaped == 'f') byte = '\f';
            else if (escaped == 'n') byte = '\n';
            else if (escaped == 'r') byte = '\r';
            else if (escaped == 't') byte = '\t';
            else return -1;
        }
        if (byte < 0x20 || used + 1 >= capacity) return -1;
        output[used++] = (char)byte;
    }
    if (*cursor != '"') return -1;
    output[used] = '\0';
    return 0;
}

static int validate_descriptor_path(const char *path) {
    char parent[PATH_MAX];
    const int parent_length = snprintf(parent, sizeof(parent), "/private/tmp/latexide-%u", geteuid());
    if (parent_length <= 0 || (size_t)parent_length >= sizeof(parent)) return -1;
    const size_t parent_size = (size_t)parent_length;
    if (strncmp(path, parent, parent_size) != 0 || path[parent_size] != '/') return -1;
    const char *name = path + parent_size + 1;
    char prefix[48];
    const int prefix_length = snprintf(prefix, sizeof(prefix), "%ld-", (long)getpid());
    if (prefix_length <= 0 || strncmp(name, prefix, (size_t)prefix_length) != 0) return -1;
    const char *random = name + prefix_length;
    if (!is_lower_hex(random, 16) || strcmp(random + 16, ".json") != 0) return -1;
    struct stat parent_stat;
    if (lstat(parent, &parent_stat) != 0 || !S_ISDIR(parent_stat.st_mode) || parent_stat.st_uid != geteuid() || (parent_stat.st_mode & 0777) != 0700) return -1;
    return 0;
}

static int read_own_descriptor(
    const char *descriptor_path,
    const char *project,
    char *endpoint,
    size_t endpoint_capacity,
    char token[65]
) {
    if (validate_descriptor_path(descriptor_path) != 0) return -1;
    const int descriptor = open(descriptor_path, O_RDONLY | O_NOFOLLOW | O_CLOEXEC);
    if (descriptor < 0) return -1;
    struct stat metadata;
    if (fstat(descriptor, &metadata) != 0 || !S_ISREG(metadata.st_mode) || metadata.st_uid != geteuid() ||
        (metadata.st_mode & 0777) != 0600 || metadata.st_nlink != 1 || metadata.st_size <= 0 || metadata.st_size > DESCRIPTOR_LIMIT) {
        close(descriptor);
        return -1;
    }
    char data[DESCRIPTOR_LIMIT + 1];
    size_t used = 0;
    while (used < (size_t)metadata.st_size) {
        const ssize_t count = read(descriptor, data + used, (size_t)metadata.st_size - used);
        if (count <= 0) {
            close(descriptor);
            secure_zero(data, sizeof(data));
            return -1;
        }
        used += (size_t)count;
    }
    close(descriptor);
    data[used] = '\0';
    char recorded_project[PATH_MAX];
    const int valid = strstr(data, "\"version\":1") != NULL &&
        extract_json_string(data, "endpoint", endpoint, endpoint_capacity) == 0 &&
        extract_json_string(data, "token", token, 65) == 0 &&
        extract_json_string(data, "project_root", recorded_project, sizeof(recorded_project)) == 0 &&
        strlen(token) == 64 && is_lower_hex(token, 64) && strcmp(recorded_project, project) == 0;
    secure_zero(data, sizeof(data));
    if (!valid) return -1;

    char expected_endpoint[PATH_MAX];
    const size_t descriptor_length = strlen(descriptor_path);
    if (descriptor_length < 5 || descriptor_length - 5 + 5 >= sizeof(expected_endpoint)) return -1;
    memcpy(expected_endpoint, descriptor_path, descriptor_length - 5);
    memcpy(expected_endpoint + descriptor_length - 5, ".sock", 6);
    if (strcmp(endpoint, expected_endpoint) != 0) return -1;
    struct stat socket_metadata;
    if (lstat(endpoint, &socket_metadata) != 0 || !S_ISSOCK(socket_metadata.st_mode) || socket_metadata.st_uid != geteuid()) return -1;
    return 0;
}

static int connect_owned_socket(const char *endpoint) {
    if (strlen(endpoint) >= sizeof(((struct sockaddr_un *)0)->sun_path)) return -1;
    const int descriptor = socket(AF_UNIX, SOCK_STREAM, 0);
    if (descriptor < 0) return -1;
    if (fcntl(descriptor, F_SETFD, FD_CLOEXEC) != 0) {
        close(descriptor);
        return -1;
    }
    int enabled = 1;
    if (setsockopt(descriptor, SOL_SOCKET, SO_NOSIGPIPE, &enabled, sizeof(enabled)) != 0) {
        close(descriptor);
        return -1;
    }
    struct timeval timeout = { .tv_sec = 2, .tv_usec = 0 };
    if (setsockopt(descriptor, SOL_SOCKET, SO_RCVTIMEO, &timeout, sizeof(timeout)) != 0 ||
        setsockopt(descriptor, SOL_SOCKET, SO_SNDTIMEO, &timeout, sizeof(timeout)) != 0) {
        close(descriptor);
        return -1;
    }
    struct sockaddr_un address;
    memset(&address, 0, sizeof(address));
    address.sun_family = AF_UNIX;
    memcpy(address.sun_path, endpoint, strlen(endpoint) + 1);
    if (connect(descriptor, (struct sockaddr *)&address, sizeof(address)) != 0) {
        close(descriptor);
        return -1;
    }
    return descriptor;
}

static int send_all(int descriptor, const char *bytes, size_t length) {
    size_t offset = 0;
    while (offset < length) {
        const ssize_t count = send(descriptor, bytes + offset, length - offset, 0);
        if (count > 0) {
            offset += (size_t)count;
            continue;
        }
        if (count < 0 && errno == EINTR) continue;
        return -1;
    }
    return 0;
}

/* Bounded JSON syntax reader for the first reply frame, never substring search. */
static void reply_json_space(const char **at, const char *end) {
    while (*at < end && (**at == ' ' || **at == '\t' || **at == '\r' || **at == '\n')) ++*at;
}
static int reply_json_string(const char **at, const char *end, const char **text, size_t *length) {
    if (*at == end || *(*at)++ != '"') return 0;
    const char *start = *at;
    while (*at < end) {
        unsigned char c = (unsigned char)*(*at)++;
        if (c == '"') { *text = start; *length = (size_t)(*at - start - 1); return 1; }
        if (c < 0x20) return 0;
        if (c == '\\') {
            if (*at == end) return 0;
            c = (unsigned char)*(*at)++;
            if (c == 'u') {
                for (int i = 0; i < 4; ++i) {
                    if (*at == end) return 0;
                    c = (unsigned char)*(*at)++;
                    if (!((c >= '0' && c <= '9') || (c >= 'a' && c <= 'f') || (c >= 'A' && c <= 'F'))) return 0;
                }
            } else if (c == 0 || strchr("\"\\/bfnrt", c) == NULL) return 0;
        }
    }
    return 0;
}
static int reply_json_value(const char **at, const char *end, unsigned depth) {
    if (depth > 64) return 0;
    reply_json_space(at, end);
    if (*at == end) return 0;
    char first = **at;
    if (first == '"') { const char *s; size_t n; return reply_json_string(at, end, &s, &n); }
    if (first == '{' || first == '[') {
        const char close = first == '{' ? '}' : ']'; ++*at;
        reply_json_space(at, end);
        if (*at < end && **at == close) { ++*at; return 1; }
        for (;;) {
            if (first == '{') {
                const char *s; size_t n;
                if (!reply_json_string(at, end, &s, &n)) return 0;
                reply_json_space(at, end);
                if (*at == end || *(*at)++ != ':') return 0;
            }
            if (!reply_json_value(at, end, depth + 1)) return 0;
            reply_json_space(at, end);
            if (*at == end) return 0;
            char separator = *(*at)++;
            if (separator == close) return 1;
            if (separator != ',') return 0;
            reply_json_space(at, end);
        }
    }
    const char *literals[] = {"true", "false", "null"};
    for (size_t i = 0; i < 3; ++i) {
        size_t n = strlen(literals[i]);
        if ((size_t)(end - *at) >= n && memcmp(*at, literals[i], n) == 0) { *at += n; return 1; }
    }
    if (**at == '-') ++*at;
    if (*at == end) return 0;
    if (**at == '0') ++*at;
    else {
        if (**at < '1' || **at > '9') return 0;
        do { ++*at; } while (*at < end && **at >= '0' && **at <= '9');
    }
    if (*at < end && **at == '.') {
        ++*at; const char *digits = *at;
        while (*at < end && **at >= '0' && **at <= '9') ++*at;
        if (*at == digits) return 0;
    }
    if (*at < end && (**at == 'e' || **at == 'E')) {
        ++*at;
        if (*at < end && (**at == '+' || **at == '-')) ++*at;
        const char *digits = *at;
        while (*at < end && **at >= '0' && **at <= '9') ++*at;
        if (*at == digits) return 0;
    }
    return 1;
}
static int reply_json_fields(const char *frame, size_t length, int result_role) {
    const char *at = frame, *end = frame + length;
    unsigned seen = 0;
    reply_json_space(&at, end);
    if (at == end || *at++ != '{') return 0;
    reply_json_space(&at, end);
    for (;;) {
        const char *key; size_t size;
        if (!reply_json_string(&at, end, &key, &size)) return 0;
        if (memchr(key, '\\', size) != NULL) return 0;
        reply_json_space(&at, end);
        if (at == end || *at++ != ':') return 0;
        reply_json_space(&at, end);
        const char *value = at;
        if (!reply_json_value(&at, end, 0)) return 0;
        unsigned field = !result_role && size == 2 && memcmp(key, "ok", 2) == 0 ? 1u :
            result_role && size == 16 && memcmp(key, "protocol_version", 16) == 0 ? 2u :
            !result_role && size == 6 && memcmp(key, "result", 6) == 0 ? 2u : 0u;
        if (field) {
            if ((seen & field) != 0) return 0;
            if (field == 1 && (at - value != 4 || memcmp(value, "true", 4) != 0)) return 0;
            if (field == 2 && (result_role ? (at - value != 1 || *value != '1') :
                    !reply_json_fields(value, (size_t)(at - value), 1))) return 0;
            seen |= field;
        }
        reply_json_space(&at, end);
        if (at == end) return 0;
        char separator = *at++;
        if (separator == '}') break;
        if (separator != ',') return 0;
        reply_json_space(&at, end);
    }
    reply_json_space(&at, end);
    return seen == (result_role ? 2u : 3u) && at == end;
}
static int reply_json_ok(const char *frame, size_t length) {
    return reply_json_fields(frame, length, 0);
}
static int reply_json_selfcheck(void) {
    const char *good[] = {"{\"ok\":true,\"result\":{\"protocol_version\":1}}",
        " { \"result\" : {\"protocol_version\":1,\"nested\":[null,false,1.5e2]}, \"ok\" : true } "};
    const char *bad[] = {"{\"ok\":true,\"result\":{\"protocol_version\":10}}",
        "{\"ok\":true,\"result\":{\"protocol_version\":1.0}}",
        "{\"ok\":true,\"result\":{\"protocol_version\":true}}",
        "{\"ok\":false,\"result\":{\"protocol_version\":1}}",
        "{\"ok\":true,\"protocol_version\":1}",
        "{\"ok\":true,\"result\":{\"nested\":{\"protocol_version\":1}}}",
        "{\"ok\":true,\"result\":{\"protocol_version\":1,\"protocol_version\":10}}",
        "{\"ok\":true,\"ok\":false,\"result\":{\"protocol_version\":1}}",
        "{\"ok\":true,\"result\":{\"protocol_version\":1}}junk",
        "{\"ok\":false}\n{\"ok\":true,\"result\":{\"protocol_version\":1}}",
        "{\"ok\":true,\"result\":{\"protocol_version\":01}}"};
    for (size_t i = 0; i < sizeof(good)/sizeof(good[0]); ++i) if (!reply_json_ok(good[i], strlen(good[i]))) return 0;
    for (size_t i = 0; i < sizeof(bad)/sizeof(bad[0]); ++i) if (reply_json_ok(bad[i], strlen(bad[i]))) return 0;
    return 1;
}

static int read_reply_line(int descriptor, char *output, size_t capacity) {
    size_t used = 0;
    const uint64_t deadline = monotonic_ns() + 2000000000ull;
    while (used + 1 < capacity && monotonic_ns() < deadline) {
        struct pollfd watched = { .fd = descriptor, .events = POLLIN | POLLHUP | POLLERR, .revents = 0 };
        const int ready = poll(&watched, 1, 100);
        if (ready < 0 && errno == EINTR) continue;
        if (ready <= 0) continue;
        const ssize_t count = recv(descriptor, output + used, capacity - used - 1, 0);
        if (count <= 0) return -1;
        const char *newline = memchr(output + used, '\n', (size_t)count);
        used += (size_t)count;
        if (newline != NULL) {
            const size_t line_length = (size_t)(newline - output);
            output[line_length] = '\0';
            return reply_json_ok(output, line_length) ? 0 : -1;
        }
    }
    return -1;
}

static const char *terminal_after_free(int descriptor) {
    struct pollfd watched = { .fd = descriptor, .events = POLLIN | POLLHUP | POLLERR, .revents = 0 };
    int ready;
    do {
        ready = poll(&watched, 1, TERMINAL_WAIT_MS);
    } while (ready < 0 && errno == EINTR);
    if (ready <= 0 || (watched.revents & POLLNVAL) != 0) return NULL;
    unsigned char byte = 0;
    const ssize_t count = recv(descriptor, &byte, 1, 0);
    if (count == 0) return "EOF";
    if (count < 0 && (errno == ECONNRESET || errno == ENOTCONN || errno == EPIPE)) return "REFUSED";
    return NULL;
}

static int path_absent(const char *path) {
    struct stat metadata;
    errno = 0;
    return lstat(path, &metadata) != 0 && errno == ENOENT;
}

int main(int argc, char **argv) {
    if (!reply_json_selfcheck()) return 66;
    if (argc != 5 || (strcmp(argv[1], "N01") != 0 && strcmp(argv[1], "N02") != 0 && strcmp(argv[1], "N03") != 0)) return 64;
    const char *case_id = argv[1];
    const char *project = argv[2];
    const char *nonce = argv[3];
    char *parent_end = NULL;
    const long expected_parent = strtol(argv[4], &parent_end, 10);
    char expected_leaf[80];
    const char *leaf = strrchr(project, '/');
    struct stat project_metadata;
    if (strlen(nonce) != 64 || !is_lower_hex(nonce, 64) ||
        parent_end == argv[4] || *parent_end != '\0' || expected_parent <= 0 ||
        (long)getppid() != expected_parent || leaf == NULL ||
        snprintf(expected_leaf, sizeof(expected_leaf), "%s-%s", case_id, nonce) <= 0 ||
        strcmp(leaf + 1, expected_leaf) != 0 || lstat(project, &project_metadata) != 0 ||
        !S_ISDIR(project_metadata.st_mode) || project_metadata.st_uid != geteuid() ||
        (project_metadata.st_mode & 0777) != 0700) return 65;
    LatexideRuntime *runtime = NULL;
    int client = -1;
    char descriptor_path[PATH_MAX] = {0};
    char endpoint[PATH_MAX] = {0};
    char token[65] = {0};
    char reply_line[REPLY_LIMIT] = {0};
    char *workspace_reply = NULL;
    char *workspace_copy = NULL;
    int reply_matching_free = 0;
    int authenticated_roundtrip = 0;
    int partial_bytes = 0;
    int freed = 0;
    int result = 1;
    const char *terminal = NULL;
    uint64_t free_begin = 0, free_end = 0;

    failure_stage = "sigpipe";
    if (!default_sigpipe()) goto cleanup;
    failure_stage = "runtime_new";
    runtime = latexide_runtime_new(project);
    if (runtime == NULL) goto cleanup;
    failure_stage = "workspace_info";
    workspace_reply = latexide_dispatch(runtime, "{\"op\":\"workspace_info\"}");
    if (workspace_reply == NULL) goto cleanup;
    workspace_copy = strdup(workspace_reply);
    latexide_string_free(workspace_reply);
    workspace_reply = NULL;
    reply_matching_free = 1;
    if (workspace_copy == NULL || strstr(workspace_copy, "\"ok\":true") == NULL ||
        extract_json_string(workspace_copy, "session_descriptor", descriptor_path, sizeof(descriptor_path)) != 0) goto cleanup;
    free(workspace_copy);
    workspace_copy = NULL;

    failure_stage = "own_descriptor";
    if (read_own_descriptor(descriptor_path, project, endpoint, sizeof(endpoint), token) != 0) goto cleanup;
    failure_stage = "own_connect";
    client = connect_owned_socket(endpoint);
    if (client < 0) goto cleanup;

    if (strcmp(case_id, "N02") == 0) {
        static const char partial[] = "{\"version\":1";
        failure_stage = "partial_send";
        if (send_all(client, partial, sizeof(partial) - 1) != 0) goto cleanup;
        partial_bytes = (int)(sizeof(partial) - 1);
    } else if (strcmp(case_id, "N03") == 0) {
        char envelope[512];
        const int length = snprintf(envelope, sizeof(envelope),
            "{\"version\":1,\"token\":\"%s\",\"request\":{\"op\":\"workspace_info\"}}\n", token);
        if (length <= 0 || (size_t)length >= sizeof(envelope)) goto cleanup;
        failure_stage = "authenticated_send";
        if (send_all(client, envelope, (size_t)length) != 0) {
            secure_zero(envelope, sizeof(envelope));
            goto cleanup;
        }
        secure_zero(envelope, sizeof(envelope));
        failure_stage = "authenticated_reply";
        if (read_reply_line(client, reply_line, sizeof(reply_line)) != 0) goto cleanup;
        authenticated_roundtrip = 1;
    }

    if (strcmp(case_id, "N03") != 0) {
        const struct timespec settle = { .tv_sec = 0, .tv_nsec = 30000000 };
        (void)nanosleep(&settle, NULL);
    }
    failure_stage = "runtime_free";
    free_begin = monotonic_ns();
    latexide_runtime_free(runtime);
    free_end = monotonic_ns();
    runtime = NULL;
    freed = 1;

    failure_stage = "terminal_observation";
    terminal = terminal_after_free(client);
    if (terminal == NULL) goto cleanup;
    failure_stage = "owned_cleanup";
    if (!path_absent(descriptor_path) || !path_absent(endpoint)) goto cleanup;
    if (!default_sigpipe()) goto cleanup;
    result = 0;

cleanup:
    if (workspace_reply != NULL) {
        latexide_string_free(workspace_reply);
        workspace_reply = NULL;
        reply_matching_free = 1;
    }
    free(workspace_copy);
    workspace_copy = NULL;
    if (runtime != NULL) {
        latexide_runtime_free(runtime);
        runtime = NULL;
        freed = 1;
    }
    if (client >= 0) close(client);
    secure_zero(token, sizeof(token));
    secure_zero(reply_line, sizeof(reply_line));

    if (result == 0) {
        printf("{\"case\":\"%s\",\"status\":\"PASS\",\"pid\":%ld,\"parent_pid\":%ld,\"nonce\":\"%s\",\"runtime_new\":1,\"runtime_free\":%d,\"matching_reply_free\":%d,\"cabi_calls_after_free\":0,\"own_client_closed\":1,\"authenticated_roundtrip\":%d,\"partial_bytes\":%d,\"terminal\":\"%s\",\"descriptor_absent\":1,\"socket_absent\":1,\"free_elapsed_ns\":%llu,\"sigpipe_default\":1}\n",
            case_id, (long)getpid(), (long)getppid(), nonce, freed, reply_matching_free, authenticated_roundtrip, partial_bytes, terminal,
            (unsigned long long)(free_end - free_begin));
        return 0;
    }
    printf("{\"case\":\"%s\",\"status\":\"FAIL\",\"pid\":%ld,\"stage\":\"%s\",\"errno\":%d,\"runtime_free\":%d,\"matching_reply_free\":%d,\"cabi_calls_after_free\":0,\"own_client_closed\":1}\n",
        case_id, (long)getpid(), failure_stage, errno, freed, reply_matching_free);
    return 1;
}
