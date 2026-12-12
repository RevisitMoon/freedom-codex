//! 支持的 macOS 构建中，各桌面补丁共用的 ASAR 资源路径。

pub(crate) struct DesktopAssets {
    pub(crate) layout: &'static str,
    pub(crate) publisher: &'static str,
    pub(crate) keyboard_settings: &'static str,
    pub(crate) keyboard_and_pets_settings: &'static str,
    pub(crate) command_palette: &'static str,
    pub(crate) native_menu_availability: &'static str,
    pub(crate) native_menu: &'static str,
}

impl DesktopAssets {
    pub(crate) fn for_build(number: &str) -> Option<Self> {
        match number {
            "38623" => Some(Self {
                layout: "webview/assets/async/448563.36528c8104.js",
                publisher: "webview/assets/async/925098.35be929f0b.js",
                keyboard_settings: "webview/assets/async/323384.4bf0868370.js",
                keyboard_and_pets_settings: "webview/assets/async/905476.459162c504.js",
                command_palette: "webview/assets/async/109103.c8664dd1a2.js",
                native_menu_availability: ".vite/build/early-bootstrap-868-051f38de38e24d78.js",
                native_menu: ".vite/build/early-bootstrap-916-0458cb84703c8c0c.js",
            }),
            "38863" => Some(Self {
                layout: "webview/assets/async/448563.6989a96064.js",
                publisher: "webview/assets/async/925098.bb78be93a0.js",
                keyboard_settings: "webview/assets/async/323384.e3ade3e9d9.js",
                keyboard_and_pets_settings: "webview/assets/async/905476.aa0f9ac484.js",
                command_palette: "webview/assets/async/398180.3d596cf765.js",
                native_menu_availability: ".vite/build/early-bootstrap-868-c80a8c56aa1c07c1.js",
                native_menu: ".vite/build/early-bootstrap-916-acea3364d7c16253.js",
            }),
            _ => None,
        }
    }
}
