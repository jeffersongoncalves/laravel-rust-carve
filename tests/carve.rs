use carve::api::{HeadingIds, RenderOptions};
use laravel::config::Env;
use laravel::testing::prelude::*;
use laravel_rust_carve::{Carve, CarveConfig, CarveServiceProvider, Error, Rule};

#[tokio::test]
async fn render_profiles() {
    let mut plain_headings = RenderOptions::default();
    plain_headings.heading_ids = HeadingIds::Off;
    let app = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(CarveServiceProvider::new().profile("plain-headings", plain_headings));
        })
        .create();
    let c = app.resolve::<Carve>().await;
    assert!(c.config().profiles.contains_key("plain-headings"));

    let raw = "```=html\n<b>raw</b>\n```";
    assert!(c.render(raw, None).unwrap().contains("&lt;b&gt;"));
    assert!(
        c.render(raw, Some("trusted"))
            .unwrap()
            .contains("<b>raw</b>")
    );
    assert_eq!(
        c.render("Hi *there*", None).unwrap(),
        "<p>Hi <strong>there</strong></p>"
    );
    assert!(matches!(
        c.render("x", Some("missing")),
        Err(Error::UnknownProfile(_))
    ));
    assert_eq!(
        c.plain_text("# Title\n\nHi *there*").unwrap(),
        "Title\n\nHi there"
    );
}

#[test]
fn validate() {
    let c = Carve::new(CarveConfig::default());
    let rule = |preset: Option<&str>, lint: bool, max_length: usize| Rule {
        preset: preset.map(str::to_owned),
        lint,
        max_length,
        ..Rule::default()
    };
    let cases = [
        ("", rule(None, true, 0), true),
        ("# Title", rule(None, false, 0), true),
        ("# Title", rule(Some("comment"), false, 0), false),
        ("Hi *there*", rule(Some("comment"), false, 0), true),
        ("**bold**", rule(None, false, 0), true),
        ("**bold**", rule(None, true, 0), false),
        ("héllo", rule(None, false, 5), true),
        ("héllo!", rule(None, false, 5), false),
    ];
    for (source, rule, ok) in cases {
        let result = c.validate(source, &rule);
        assert!(
            if ok {
                result.is_ok()
            } else {
                matches!(result, Err(Error::Invalid { .. }))
            },
            "{source:?} {rule:?}: {result:?}"
        );
    }
}
