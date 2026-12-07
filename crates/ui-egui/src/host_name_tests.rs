//! The name a host page stores a document under, and the titles following it.

use egui::vec2;

use crate::PdfCraftApp;

/// A host page renamed the file when it stored it (a Save As there, or its library
/// de-duplicating it): the tab and window titles name the document, so they must follow.
#[test]
fn a_host_name_replaces_the_old_one_in_the_title_bar() {
    let mut h = egui_kittest::Harness::builder().with_size(vec2(1400.0, 900.0)).build_eframe(|cc| {
        crate::PdfCraftApp::install_runtime(&cc.egui_ctx);
        let mut app = PdfCraftApp::for_unit_tests();
        let bytes = app.session.create_blank(300.0, 400.0, 1).unwrap();
        app.open_bytes(&egui::Context::default(), "a.pdf", None, bytes.as_ref().clone()).unwrap();
        app
    });
    h.run_steps(2);
    let id = h.state().views[0].id;
    assert_eq!(h.state().session.get(id).unwrap().name, "a.pdf");

    h.state_mut().session.adopt_host_name(id, "b.pdf");
    h.run_steps(2);

    let app = h.state();
    assert_eq!(app.session.get(id).unwrap().name, "b.pdf", "the document is the file the host stored");
    assert!(app.window_title.contains("b.pdf"), "{:?}", app.window_title);

    h.state_mut().session.adopt_host_name(id, "");
    assert_eq!(h.state().session.get(id).unwrap().name, "b.pdf", "a host that says nothing renames nothing");
}
