//! 界面层。只依赖核心与解码器，不依赖主程序。

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

/// 在 `test-support` 构建中把元素注册为可查询的测试目标；生产构建原样返回。
/// 只包住已经带 `.id(...)` 的元素，避免为测试改变布局。
#[cfg(feature = "test-support")]
macro_rules! observe {
    ($element:expr) => {{
        use gpui_kit::test::TestSupportExt as _;
        $element.test_support()
    }};
}

#[cfg(not(feature = "test-support"))]
macro_rules! observe {
    ($element:expr) => {
        $element
    };
}

mod empty_state;
mod image_payload;
mod status_bar;
mod theme;
mod thumbnail_strip;
mod toolbar;
mod tooltip;
mod viewer_app;

/// 空状态文案。窗口尚未打开图片时显示。
pub const EMPTY_STATE_LABEL: &str = "打开图片或拖入文件夹";

pub use empty_state::EmptyState;
pub use image_payload::paths_from_urls;
pub use viewer_app::ViewerApp;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_state_label_matches_mvp() {
        assert_eq!(EMPTY_STATE_LABEL, "打开图片或拖入文件夹");
    }

    #[test]
    fn ui_can_name_decoder_errors() {
        fn _assert_decode_error(
            err: biuviewer_decoder::DecodeError,
        ) -> biuviewer_core::ViewerError {
            err
        }
    }
}
