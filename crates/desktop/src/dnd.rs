use alloc::string::String;

pub fn accepts(mime: &str) -> bool {
    mime == vb::MIME_URI_LIST
}

pub fn drop_text(data: &[u8]) -> String {
    String::from_utf8_lossy(data).into_owned()
}
