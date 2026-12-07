use std::sync::{Arc, OnceLock};

use quotabar_core::{scheduler::UsageSnapshot, UsageStatus};
use tauri::image::Image;

const WIDTH: u32 = 460;
const HEIGHT: u32 = 64;
const FONT: &[u8] = include_bytes!("../icons/NotoSans-Regular.ttf");

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TrayValues {
    pub primary: Option<u8>,
    pub secondary: Option<u8>,
}

impl TrayValues {
    pub fn from_snapshot(snapshot: &UsageSnapshot, enabled: bool) -> Self {
        if !enabled {
            return Self::default();
        }
        let Some(usage) = snapshot.usage.as_ref() else {
            return Self::default();
        };
        if !matches!(
            usage.status,
            UsageStatus::Connected | UsageStatus::Partial | UsageStatus::Stale
        ) {
            return Self::default();
        }
        let percent = |id: &str| {
            usage
                .windows
                .iter()
                .find(|window| window.id == id)
                .and_then(|window| window.remaining_percent)
                .filter(|value| value.is_finite() && (0.0..=100.0).contains(value))
                .map(|value| value.round() as u8)
        };
        Self {
            primary: percent("primary"),
            secondary: percent("secondary"),
        }
    }
}

fn fontdb() -> Arc<resvg::usvg::fontdb::Database> {
    static FONTDB: OnceLock<Arc<resvg::usvg::fontdb::Database>> = OnceLock::new();
    Arc::clone(FONTDB.get_or_init(|| {
        let mut db = resvg::usvg::fontdb::Database::new();
        db.load_font_data(FONT.to_vec());
        Arc::new(db)
    }))
}

fn label(value: Option<u8>) -> String {
    value.map_or_else(|| "N/D".into(), |percent| format!("{percent}%"))
}

pub fn render(values: TrayValues) -> Option<Image<'static>> {
    // The panel scales this wide StatusNotifierItem to its own height. Keep the
    // canvas close to the artwork so the bars and numbers remain readable.
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}" viewBox="0 0 {WIDTH} {HEIGHT}">
          <defs>
            <linearGradient id="bars" x2="1" y2="1"><stop stop-color="#c4a7e7"/><stop offset="1" stop-color="#ebbcba"/></linearGradient>
            <linearGradient id="letter" x2="0" y2="1"><stop stop-color="#b7a3ff"/><stop offset="1" stop-color="#eb9bd1"/></linearGradient>
          </defs>
          <rect x="10" y="30" width="12" height="22" rx="6" fill="url(#bars)"/>
          <rect x="31" y="18" width="12" height="34" rx="6" fill="url(#bars)"/>
          <rect x="52" y="5" width="12" height="47" rx="6" fill="url(#bars)"/>
          <text x="110" y="48" font-family="Noto Sans" font-size="45" fill="url(#letter)">S</text>
          <text x="145" y="48" font-family="Noto Sans" font-size="43" fill="#f4f1fa">{}</text>
          <text x="274" y="48" font-family="Noto Sans" font-size="45" fill="url(#letter)">W</text>
          <text x="326" y="48" font-family="Noto Sans" font-size="43" fill="#f4f1fa">{}</text>
        </svg>"##,
        label(values.primary),
        label(values.secondary),
    );
    let options = resvg::usvg::Options {
        fontdb: fontdb(),
        ..Default::default()
    };
    let tree = resvg::usvg::Tree::from_str(&svg, &options).ok()?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(WIDTH, HEIGHT)?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::default(),
        &mut pixmap.as_mut(),
    );
    let mut rgba = pixmap.data().to_vec();
    for pixel in rgba.chunks_exact_mut(4) {
        let alpha = u32::from(pixel[3]);
        if alpha == 0 {
            continue;
        }
        for channel in &mut pixel[..3] {
            *channel = ((u32::from(*channel) * 255) / alpha).min(255) as u8;
        }
    }
    Some(Image::new_owned(rgba, WIDTH, HEIGHT))
}

#[cfg(test)]
mod tests {
    use super::{render, TrayValues};
    use quotabar_core::scheduler::UsageSnapshot;
    use quotabar_core::{
        Provider, ProviderUsage, UsagePeriod, UsageSource, UsageStatus, UsageWindow,
    };

    fn snapshot() -> UsageSnapshot {
        UsageSnapshot {
            usage: Some(ProviderUsage {
                provider: Provider::Codex,
                source: UsageSource::Cli,
                plan: None,
                account: None,
                status: UsageStatus::Connected,
                windows: [("primary", Some(42.4)), ("secondary", None)]
                    .into_iter()
                    .map(|(id, remaining_percent)| UsageWindow {
                        id: id.into(),
                        label: id.into(),
                        period: UsagePeriod::Custom,
                        duration_seconds: None,
                        used_percent: None,
                        remaining_percent,
                        resets_at: None,
                        model: None,
                        shared_quota_id: None,
                    })
                    .collect(),
                updated_at: None,
                error: None,
            }),
            last_failure: None,
            stale: true,
        }
    }

    #[test]
    fn preserves_missing_values_without_inventing_percentages() {
        let value = snapshot();
        assert_eq!(
            TrayValues::from_snapshot(&value, true),
            TrayValues {
                primary: Some(42),
                secondary: None,
            }
        );
        assert_eq!(
            TrayValues::from_snapshot(&value, false),
            TrayValues::default()
        );
    }

    #[test]
    fn renders_available_and_missing_values() {
        let image = render(TrayValues {
            primary: Some(42),
            secondary: Some(68),
        })
        .expect("indicator should render");
        assert_eq!(image.rgba()[3], 0, "canvas background is transparent");
        assert!(image.rgba().chunks_exact(4).any(|pixel| pixel[3] != 0));
        assert!(render(TrayValues::default()).is_some());
    }
}
