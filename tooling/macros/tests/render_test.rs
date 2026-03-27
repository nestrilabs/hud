#[test]
fn test_derive_render() {
    use hud_macros::Render;

    #[derive(Render)]
    struct _Element;
}
