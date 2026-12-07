/// Told every frame whether any tab has unsaved work, or an OCR review is not yet accepted or
/// rejected, so a host page can warn before leaving.
pub type HostDirtyFn = Box<dyn FnMut(bool)>;

/// Delivers a saved document to an embedding web page: name, bytes, and whether Save As was requested.
pub type HostSaveFn = Box<dyn Fn(&str, &[u8], bool) -> Result<(), String>>;

/// Asked every frame for the name the host page stored the last save under, once: a Save As
/// renamed the file there, or the page's library de-duplicated it, and the titles follow.
pub type HostNameFn = Box<dyn FnMut() -> Option<String>>;
