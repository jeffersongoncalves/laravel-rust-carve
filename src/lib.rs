//! [Carve](https://markup-carve.github.io/carve/) markup for Laravel for Rust: named render
//! profiles, a validation rule (preset, strict, lint, max length) and a plain-text excerpt.
//!
//! A Rust take on markup-carve/laravel-carve, built on `carve-lang` (carve-rs).

use std::collections::BTreeMap;
use std::fmt;

use carve::api::{self, LintOptions, ParseOptions};
pub use carve::api::{HeadingIds, Profile, RenderOptions};
use carve::export::{self, PlainTextExportOptions};
use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

pub use carve::api::Entry;

/// Why a call failed.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// No profile by that name.
    UnknownProfile(String),
    /// Source a [`Rule`] refused; `reason` is what to show next to the field.
    Invalid { reason: String },
    /// The engine refused (an option, an input over its limit).
    Engine(api::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownProfile(name) => write!(f, "carve: unknown profile {name:?}"),
            Self::Invalid { reason } => write!(f, "not valid Carve markup: {reason}"),
            Self::Engine(error) => write!(f, "carve: {error}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<api::Error> for Error {
    fn from(error: api::Error) -> Self {
        Self::Engine(error)
    }
}

pub type Result<T> = std::result::Result<T, Error>;

/// The profiles (carve-lang `RenderOptions` by name) and the default one's name.
#[derive(Debug, Clone)]
pub struct CarveConfig {
    /// `CARVE_DEFAULT_PROFILE`, default `default`.
    pub default: String,
    pub profiles: BTreeMap<String, RenderOptions>,
}

impl Default for CarveConfig {
    /// laravel-carve's profiles: `default` (raw HTML escaped), `comment` (the comment preset) and
    /// `trusted` (raw HTML allowed: only for content you trust).
    fn default() -> Self {
        let mut comment = RenderOptions::default();
        comment.profile = Profile::Comment;
        let mut trusted = RenderOptions::default();
        trusted.raw_html = true;
        Self {
            default: "default".to_owned(),
            profiles: BTreeMap::from([
                ("default".to_owned(), RenderOptions::default()),
                ("comment".to_owned(), comment),
                ("trusted".to_owned(), trusted),
            ]),
        }
    }
}

/// A validation rule. The default only checks that the source renders.
#[derive(Debug, Clone, Default)]
pub struct Rule {
    /// Refuse markup the preset doesn't allow (`comment`, `article`, `minimal`).
    pub preset: Option<String>,
    /// Refuse parse and render warnings.
    pub strict: bool,
    /// Refuse lint findings.
    pub lint: bool,
    /// Characters, `0` = no limit.
    pub max_length: usize,
}

/// The service: `Inject<Carve>` in handlers, [`Carve::new`] outside the framework.
#[derive(Debug, Clone)]
pub struct Carve {
    config: CarveConfig,
}

impl Carve {
    #[must_use]
    pub const fn new(config: CarveConfig) -> Self {
        Self { config }
    }

    #[must_use]
    pub const fn config(&self) -> &CarveConfig {
        &self.config
    }

    fn profile(&self, name: Option<&str>) -> Result<&RenderOptions> {
        let name = name.unwrap_or(&self.config.default);
        self.config
            .profiles
            .get(name)
            .ok_or_else(|| Error::UnknownProfile(name.to_owned()))
    }

    /// Carve source as HTML with a profile (`None` = the default one). The engine escapes raw HTML
    /// unless the profile allows it.
    ///
    /// # Errors
    ///
    /// An unknown profile, or the engine refusing.
    pub fn render(&self, source: &str, profile: Option<&str>) -> Result<String> {
        Ok(api::render(source, self.profile(profile)?)?)
    }

    /// The source as plain text, for table cells and excerpts.
    ///
    /// # Errors
    ///
    /// The engine refusing.
    pub fn plain_text(&self, source: &str) -> Result<String> {
        let tree = api::parse(source, &ParseOptions::default())?;
        let text = export::to_plain_text(&tree, &PlainTextExportOptions::default())?;
        Ok(text.output.trim().to_owned())
    }

    /// The source's lint findings (such as Markdown's `**bold**`).
    ///
    /// # Errors
    ///
    /// The engine refusing.
    pub fn lint(&self, source: &str) -> Result<Vec<Entry>> {
        Ok(api::lint(source, &LintOptions::default())?
            .diagnostics
            .into_iter()
            .filter(|e| e.channel.as_str() == "lint")
            .collect())
    }

    /// Checks source against `rule`. Empty source is valid.
    ///
    /// # Errors
    ///
    /// [`Error::Invalid`] for refused source, [`Error::UnknownProfile`] for an unknown preset,
    /// [`Error::Engine`] when the engine failed.
    pub fn validate(&self, source: &str, rule: &Rule) -> Result<()> {
        if source.is_empty() {
            return Ok(());
        }
        let invalid = |reason: String| Err(Error::Invalid { reason });
        if rule.max_length > 0 && source.chars().count() > rule.max_length {
            return invalid(format!("must not exceed {} characters", rule.max_length));
        }
        let mut options = RenderOptions::default();
        if let Some(preset) = &rule.preset {
            options.profile = preset
                .parse::<Profile>()
                .map_err(|_| Error::UnknownProfile(preset.clone()))?;
        }
        let rendered = api::render_with_diagnostics(source, &options)?;
        for entry in &rendered.diagnostics {
            if entry.code.as_str().starts_with("profile-") {
                return invalid(format!(
                    "markup is not allowed by the {} preset",
                    rule.preset.as_deref().unwrap_or("full")
                ));
            }
            if rule.strict && matches!(entry.severity.as_str(), "warning" | "error") {
                return invalid(entry.message.clone());
            }
        }
        if rule.lint
            && let Some(finding) = self.lint(source)?.into_iter().next()
        {
            return invalid(finding.message);
        }
        Ok(())
    }
}

/// Registers [`Carve`] with laravel-carve's profiles plus the ones added with
/// [`profile`](Self::profile).
#[derive(Default)]
pub struct CarveServiceProvider {
    profiles: Vec<(String, RenderOptions)>,
}

impl CarveServiceProvider {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds (or replaces) a profile.
    #[must_use]
    pub fn profile(mut self, name: impl Into<String>, options: RenderOptions) -> Self {
        self.profiles.push((name.into(), options));
        self
    }
}

impl ServiceProvider for CarveServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let mut carve = CarveConfig::default();
        carve.profiles.extend(self.profiles.iter().cloned());
        if let Some(default) = env.get::<String>("CARVE_DEFAULT_PROFILE") {
            carve.default = default;
        }
        config.set(carve);
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<CarveConfig>().clone();
        app.instance(Carve::new(config));
    }
}
