/* Owned external clients only. A's handshake/peek is not an inner auth/read hook. */
#define main maintained_lifecycle_main
#include "ffi_session_lifecycle.c"
#undef main
#include <pthread.h>

static int pending_peek(int fd) {
    struct pollfd watched = {.fd=fd,.events=POLLIN|POLLHUP|POLLERR,.revents=0};
    if (poll(&watched,1,0) != 0) return 0;
    unsigned char byte;
    errno=0;
    return recv(fd,&byte,1,MSG_PEEK|MSG_DONTWAIT)<0 && (errno==EAGAIN || errno==EWOULDBLOCK);
}

/* 0 valid reply; 1 explicit deadline; -1 terminal/invalid reply. */
static int reply_until(int fd,uint64_t deadline) {
    char reply[REPLY_LIMIT];size_t used=0;
    while (monotonic_ns()<deadline && used+1<sizeof(reply)) {
        uint64_t now=monotonic_ns();
        if (now>=deadline) break;
        uint64_t remaining=deadline-now;
        int ms=(int)((remaining+999999ull)/1000000ull);
        struct pollfd watched={.fd=fd,.events=POLLIN|POLLHUP|POLLERR,.revents=0};
        int ready=poll(&watched,1,ms);
        if (ready<0 && errno==EINTR) continue;
        if (ready<0) return -1;
        if (ready==0) continue;
        ssize_t n=recv(fd,reply+used,sizeof(reply)-used-1,MSG_DONTWAIT);
        if (n<0 && (errno==EINTR || errno==EAGAIN || errno==EWOULDBLOCK)) continue;
        if (n<=0) return -1;
        used+=(size_t)n;reply[used]='\0';
        const char *newline=memchr(reply,'\n',used);
        if (newline!=NULL) {
            int ok=reply_json_ok(reply,(size_t)(newline-reply));
            secure_zero(reply,sizeof(reply));return ok?0:-1;
        }
    }
    int status=used+1>=sizeof(reply)?-1:1;
    secure_zero(reply,sizeof(reply));return status;
}

struct held_client {
    pthread_mutex_t mutex;pthread_cond_t cond;
    int fd,ready,release,send_ok,pending_before,pending_after,completed_reply,hard_expired;
    char envelope[512];size_t envelope_length;
    uint64_t ready_ns,newline_ns,close_begin_ns,closed_ns;
};

static void *hold_client(void *argument) {
    struct held_client *a=argument;
    a->send_ok=send_all(a->fd,a->envelope,a->envelope_length)==0;
    a->pending_before=a->send_ok && pending_peek(a->fd);
    a->ready_ns=monotonic_ns();
    struct timespec hard;clock_gettime(CLOCK_REALTIME,&hard);hard.tv_sec+=2;
    pthread_mutex_lock(&a->mutex);a->ready=1;pthread_cond_broadcast(&a->cond);
    while (!a->release) {
        int code=pthread_cond_timedwait(&a->cond,&a->mutex,&hard);
        if (code==ETIMEDOUT) {a->hard_expired=1;break;}
        if (code!=0) {a->hard_expired=1;break;}
    }
    int finish=a->release && !a->hard_expired;
    pthread_mutex_unlock(&a->mutex);
    a->pending_after=pending_peek(a->fd);
    if (finish && a->pending_after && send_all(a->fd,"\n",1)==0) {
        a->newline_ns=monotonic_ns();
        a->completed_reply=reply_until(a->fd,a->ready_ns+2000000000ull)==0;
    }
    a->close_begin_ns=monotonic_ns();close(a->fd);a->fd=-1;a->closed_ns=monotonic_ns();
    secure_zero(a->envelope,sizeof(a->envelope));return NULL;
}

/* Bind only the runner's own exclusive fixture, before creating a Runtime. */
static int progress_fixture_file(int directory, const char *name, const char *expected, size_t length) {
    if (length > 256) return 0;
    int fd = openat(directory, name, O_RDONLY | O_NOFOLLOW | O_CLOEXEC);
    if (fd < 0) return 0;
    struct stat metadata;
    int valid = fstat(fd, &metadata) == 0 && S_ISREG(metadata.st_mode) &&
        metadata.st_uid == geteuid() && (metadata.st_mode & 0777) == 0600 &&
        metadata.st_nlink == 1 && metadata.st_size == (off_t)length;
    char bytes[256]; size_t used = 0;
    while (valid && used < length) {
        ssize_t count = read(fd, bytes + used, length - used);
        if (count < 0 && errno == EINTR) continue;
        if (count <= 0) { valid = 0; break; }
        used += (size_t)count;
    }
    valid = valid && used == length && memcmp(bytes, expected, length) == 0;
    secure_zero(bytes, sizeof(bytes)); close(fd); return valid;
}
static int progress_fixture(const char *project, const char *nonce, const struct stat *named) {
    static const char main_bytes[] = "% own Session progress fixture\n\\documentclass{article}\n\\begin{document}own fixture\\end{document}\n";
    int directory = open(project, O_RDONLY | O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC);
    if (directory < 0) return 0;
    struct stat held;
    int valid = fstat(directory, &held) == 0 && S_ISDIR(held.st_mode) &&
        held.st_uid == geteuid() && (held.st_mode & 0777) == 0700 &&
        held.st_dev == named->st_dev && held.st_ino == named->st_ino &&
        progress_fixture_file(directory, "NONCE", nonce, 64) &&
        progress_fixture_file(directory, "main.tex", main_bytes, sizeof(main_bytes) - 1);
    close(directory); return valid;
}

static int progress_main(int argc,char **argv) {
    if (argc!=5 || (strcmp(argv[1],"H01")!=0 && strcmp(argv[1],"S01")!=0)) return 64;
    const char *name=argv[1],*project=argv[2],*nonce=argv[3];
    char *tail=NULL;long parent=strtol(argv[4],&tail,10);char leaf[80];
    const char *actual=strrchr(project,'/');struct stat pm;
    if (strlen(nonce)!=64 || !is_lower_hex(nonce,64) || tail==argv[4] || *tail!='\0' || parent<=0 ||
        parent!=(long)getppid() || actual==NULL || snprintf(leaf,sizeof(leaf),"%s-%s",name,nonce)<=0 ||
        strcmp(actual+1,leaf)!=0 || lstat(project,&pm)!=0 || !S_ISDIR(pm.st_mode) || pm.st_uid!=geteuid() || (pm.st_mode&0777)!=0700) return 65;
    if (!progress_fixture(project, nonce, &pm)) return 65;
    int slow=strcmp(name,"S01")==0,result=1,b=-1,thread_started=0,matching_free=0,freed=0;
    int b_outcome=-1,b_late=0,cleanup_ok=0;
    uint64_t b_start=0,b_end=0,b_late_ns=0;
    LatexideRuntime *runtime=NULL;char descriptor_path[PATH_MAX]={0},endpoint[PATH_MAX]={0},token[65]={0};
    char *reply=NULL;char envelope[512]={0};pthread_t own_thread;
    struct held_client a={.mutex=PTHREAD_MUTEX_INITIALIZER,.cond=PTHREAD_COND_INITIALIZER,.fd=-1};
    failure_stage="sigpipe";if (!default_sigpipe()) goto cleanup;
    failure_stage="runtime_new";runtime=latexide_runtime_new(project);if (runtime==NULL) goto cleanup;
    failure_stage="workspace_info";reply=latexide_dispatch(runtime,"{\"op\":\"workspace_info\"}");if (reply==NULL) goto cleanup;
    int extracted=strstr(reply,"\"ok\":true")!=NULL && extract_json_string(reply,"session_descriptor",descriptor_path,sizeof(descriptor_path))==0;
    latexide_string_free(reply);reply=NULL;matching_free=1;if (!extracted) goto cleanup;
    failure_stage="descriptor";if (read_own_descriptor(descriptor_path,project,endpoint,sizeof(endpoint),token)!=0) goto cleanup;
    int length=snprintf(envelope,sizeof(envelope),"{\"version\":1,\"token\":\"%s\",\"request\":{\"op\":\"workspace_info\"}}",token);
    if (length<=0 || (size_t)length+1>=sizeof(envelope)) goto cleanup;
    if (slow) {
        failure_stage="A_connect";a.fd=connect_owned_socket(endpoint);if (a.fd<0) goto cleanup;
        memcpy(a.envelope,envelope,(size_t)length);a.envelope_length=(size_t)length;
        failure_stage="A_thread";if (pthread_create(&own_thread,NULL,hold_client,&a)!=0) goto cleanup;thread_started=1;
        struct timespec deadline;clock_gettime(CLOCK_REALTIME,&deadline);deadline.tv_sec+=2;
        pthread_mutex_lock(&a.mutex);
        while (!a.ready) {if (pthread_cond_timedwait(&a.cond,&a.mutex,&deadline)!=0) break;}
        int ready=a.ready && a.send_ok && a.pending_before;pthread_mutex_unlock(&a.mutex);
        failure_stage="A_own_handshake";if (!ready) goto cleanup;
    }
    failure_stage="B_connect";b=connect_owned_socket(endpoint);if (b<0) goto cleanup;
    envelope[length++]='\n';failure_stage="B_send";b_start=monotonic_ns();if (send_all(b,envelope,(size_t)length)!=0) goto cleanup;
    secure_zero(envelope,sizeof(envelope));secure_zero(token,sizeof(token));
    failure_stage="B_reply";b_outcome=reply_until(b,b_start+1000000000ull);b_end=monotonic_ns();
    if (thread_started) {
        pthread_mutex_lock(&a.mutex);a.release=1;pthread_cond_broadcast(&a.cond);pthread_mutex_unlock(&a.mutex);
        pthread_join(own_thread,NULL);thread_started=0;
        if (b_outcome==1) {b_late=reply_until(b,b_start+2000000000ull)==0;b_late_ns=monotonic_ns();}
    }
    failure_stage="progress_oracle";
    if (b_outcome==0 && b_start>0 && b_end>=b_start && b_end-b_start<=1000000000ull && (!slow || (a.pending_before && a.pending_after && a.completed_reply && !a.hard_expired &&
        b_end<a.newline_ns && b_end<a.close_begin_ns && a.close_begin_ns-a.ready_ns<2000000000ull))) result=0;
cleanup:
    if (thread_started) {
        pthread_mutex_lock(&a.mutex);a.release=1;pthread_cond_broadcast(&a.cond);pthread_mutex_unlock(&a.mutex);
        pthread_join(own_thread,NULL);thread_started=0;
    } else if (a.fd>=0) {close(a.fd);a.fd=-1;}
    if (b>=0) {close(b);b=-1;}
    if (reply!=NULL) {latexide_string_free(reply);matching_free=1;reply=NULL;}
    if (runtime!=NULL) {latexide_runtime_free(runtime);runtime=NULL;freed=1;}
    if (descriptor_path[0] && endpoint[0]) cleanup_ok=path_absent(descriptor_path) && path_absent(endpoint);
    if (!cleanup_ok || !freed || !matching_free || !default_sigpipe()) result=1;
    secure_zero(token,sizeof(token));secure_zero(envelope,sizeof(envelope));secure_zero(a.envelope,sizeof(a.envelope));
    pthread_cond_destroy(&a.cond);pthread_mutex_destroy(&a.mutex);
    printf("{\"case\":\"%s\",\"status\":\"%s\",\"stage\":\"%s\",\"pid\":%ld,\"parent_pid\":%ld,\"nonce\":\"%s\",\"B_outcome\":%d,\"B_elapsed_ns\":%llu,\"B_start_ns\":%llu,\"B_end_ns\":%llu,\"B_late_reply\":%d,\"B_late_ns\":%llu,\"A_pending_before\":%d,\"A_pending_after\":%d,\"A_completed_reply\":%d,\"A_hard_expired\":%d,\"A_ready_ns\":%llu,\"A_newline_ns\":%llu,\"A_close_begin_ns\":%llu,\"A_closed_ns\":%llu,\"runtime_free\":%d,\"matching_reply_free\":%d,\"owned_endpoints_absent\":%d,\"SIGPIPE_default\":%d}\n",
        name,result==0?"PASS":"FAIL",failure_stage,(long)getpid(),(long)getppid(),nonce,b_outcome,
        (unsigned long long)(b_end>=b_start?b_end-b_start:0),(unsigned long long)b_start,(unsigned long long)b_end,b_late,(unsigned long long)b_late_ns,
        a.pending_before,a.pending_after,a.completed_reply,a.hard_expired,(unsigned long long)a.ready_ns,(unsigned long long)a.newline_ns,
        (unsigned long long)a.close_begin_ns,(unsigned long long)a.closed_ns,freed,matching_free,cleanup_ok,default_sigpipe());
    return result;
}
int main(int argc,char **argv) {
    if (!reply_json_selfcheck()) return 66;
    if (argc>1 && (strcmp(argv[1],"N01")==0 || strcmp(argv[1],"N02")==0 || strcmp(argv[1],"N03")==0)) return maintained_lifecycle_main(argc,argv);
    return progress_main(argc,argv);
}
