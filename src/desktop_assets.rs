//! 支持的 macOS 构建中，各桌面补丁共用的 ASAR 资源路径。

#[derive(Clone, Copy)]
pub(crate) enum PublisherLayout {
    Build38623,
    Build39845,
    Build40556,
}

pub(crate) struct DesktopAssets {
    pub(crate) layout: &'static str,
    pub(crate) publisher: &'static str,
    pub(crate) publisher_layout: PublisherLayout,
    pub(crate) keyboard_settings: &'static str,
    pub(crate) keyboard_and_pets_settings: &'static str,
    pub(crate) command_palette: &'static str,
    pub(crate) activity_view: &'static str,
    pub(crate) native_menu_availability: &'static str,
    pub(crate) native_menu: &'static str,
}

impl DesktopAssets {
    pub(crate) fn for_build(number: &str) -> Option<Self> {
        match number {
            "38623" => Some(Self {
                layout: "webview/assets/async/448563.36528c8104.js",
                publisher: "webview/assets/async/925098.35be929f0b.js",
                publisher_layout: PublisherLayout::Build38623,
                keyboard_settings: "webview/assets/async/323384.4bf0868370.js",
                keyboard_and_pets_settings: "webview/assets/async/905476.459162c504.js",
                command_palette: "webview/assets/async/109103.c8664dd1a2.js",
                activity_view: "webview/assets/async/944155.62daa825d9.js",
                native_menu_availability: ".vite/build/early-bootstrap-868-051f38de38e24d78.js",
                native_menu: ".vite/build/early-bootstrap-916-0458cb84703c8c0c.js",
            }),
            "38863" => Some(Self {
                layout: "webview/assets/async/448563.6989a96064.js",
                publisher: "webview/assets/async/925098.bb78be93a0.js",
                publisher_layout: PublisherLayout::Build38623,
                keyboard_settings: "webview/assets/async/323384.e3ade3e9d9.js",
                keyboard_and_pets_settings: "webview/assets/async/905476.aa0f9ac484.js",
                command_palette: "webview/assets/async/398180.3d596cf765.js",
                activity_view: "webview/assets/async/944155.62daa825d9.js",
                native_menu_availability: ".vite/build/early-bootstrap-868-c80a8c56aa1c07c1.js",
                native_menu: ".vite/build/early-bootstrap-916-acea3364d7c16253.js",
            }),
            "39845" => Some(Self {
                layout: "webview/assets/async/448563.33b4b6548c.js",
                publisher: "webview/assets/async/925098.0c15dd9d53.js",
                publisher_layout: PublisherLayout::Build39845,
                keyboard_settings: "webview/assets/async/323384.df36200833.js",
                keyboard_and_pets_settings: "webview/assets/async/905476.748e78fff8.js",
                command_palette: "webview/assets/async/398180.3d596cf765.js",
                activity_view: "webview/assets/async/944155.e46d171c5f.js",
                native_menu_availability: ".vite/build/early-bootstrap-868-440a2c053089a051.js",
                native_menu: ".vite/build/early-bootstrap-916-154008c1c4a0eeaa.js",
            }),
            "40556" => Some(Self {
                layout: "webview/assets/async/448563.52dbe3f1e8.js",
                publisher: "webview/assets/async/925098.04bcbc9e79.js",
                publisher_layout: PublisherLayout::Build40556,
                keyboard_settings: "webview/assets/async/323384.478d3886aa.js",
                keyboard_and_pets_settings: "webview/assets/async/905476.cfff78f9ec.js",
                command_palette: "webview/assets/async/398180.3d596cf765.js",
                activity_view: "webview/assets/async/944155.e46d171c5f.js",
                native_menu_availability: ".vite/build/early-bootstrap-868-e980d0acd4017e78.js",
                native_menu: ".vite/build/early-bootstrap-916-d7f9461fabeceed4.js",
            }),
            _ => None,
        }
    }
}
