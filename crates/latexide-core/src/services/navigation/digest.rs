//! Local integrity wrapper over the existing shared Core SHA-256 helper.
pub(super) fn hex(bytes: &[u8]) -> String { crate::recovery::durable::raw_digest(bytes) }

#[cfg(test)]
mod publication_digest_tests {
    #[test]
    fn shared_sha256_padding_boundaries() {
        assert_eq!(super::hex(&[b'a';55]),"9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318");
        assert_eq!(super::hex(&[b'a';56]),"b35439a4ac6f0948b6d6f9e3c6af0f5f590ce20f1bde7090ef7970686ec6738a");
        assert_eq!(super::hex(&[b'a';64]),"ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb");
    }
}
