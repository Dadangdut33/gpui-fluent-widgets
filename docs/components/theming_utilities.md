# Theming, Motion, Backdrop, Scroll & Utilities

`gpui_fluent_widgets::common` and crate root

![Theme, Skins, Backdrop, Max FPS & Smooth Scroll](../screenshots/theme-backdrop-mica.png)

## Exports

- **Versioning:** `VERSION`, `LibraryVersion`, `version()`, `version_info()`
- **Theme & Backdrops:** `FluentTheme`, `ThemeMode` (`Dark`, `Light`, `System`), `ThemeColor`, `FluentSkin`, `FluentSkinSet`, `WindowBackdrop` (`Opaque`, `Mica`, `MicaAlt`, `Acrylic`, `Transparent`), `apply_window_backdrop`, `theme_for_window`, `system_theme_mode`, `resolve_theme_mode`
- **Integrated Motion & FPS:** `FluentMotion`, `AnimationPreset`, `FluentAnimationType`, `MaxFps` (`FollowMonitor`, `Custom(u32)`, `Uncapped`), `detect_monitor_refresh_hz()`, `fluent_fade_in`, `fluent_slide_in_x`, `fluent_slide_in_y`, `fluent_pop_in`, `Tween`, `UiAnimator`
- **Global Scroll & Toast Config:** `FluentScrollConfig`, `SmoothMode`, `SmoothScrollEngine`, `FluentToastConfig`, `InfoBarPosition`, `DEFAULT_TOAST_DURATION_MS`
- **Color, Typography & App Utilities:** `ColorTinter`, `ThemeColorSet`, `FluentThemeColor`, `FluentSystemColor`, `Hsv`, `parse_hex_color`, `format_hex`, `mix_rgba`, `rgba_with_alpha`, `DominantColor`, `FluentTypeRole`, `interface_font`, `Router`, `StackedHistory`, `ConfigItem`, `ConfigValidator`, `TextWrap`, `FluentTranslator`
