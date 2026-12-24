# Changelog

All notable changes to `gpui-fluent-widgets` will be documented in this file.

This project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html) and [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.1.0] - 2026-12-25

### Added
- **Window & Backdrop Integration:** Custom client-drawn frameless window (`fluent_frameless_window`, `fluent_frameless_title_bar`, `fluent_frameless_window_options_with_backdrop`), OS backdrop materials (`WindowBackdrop`: Windows 11 `Mica`, `MicaAlt`, `Acrylic`, macOS Vibrancy, Linux compositor blur, `Transparent`), and auto-sizing floating popup windows (`PopupWindowManager`, `PopupWindowOptions`, transparent non-rectangular callouts, opt-in `follow_window`).
- **Theming, Motion, Scroll & Toast Engine:** Immutable `Copy` `FluentTheme` with 16 built-in skins, dynamic 7-step HSV accent ramps, Follow System / Dark / Light mode syncing, integrated `FluentMotion` + `MaxFps` (defaults to `FollowMonitor`), `FluentScrollConfig` with browser-style boundary pass-through and per-component overrides, and `FluentToastConfig` with auto-dismiss countdown bars and per-toast position overrides.
- **Layout Suite:** `Center`, `Flex`, `Group`, `Stack`, `Space`, `SimpleGrid`, 12-column `Grid` / `GridCol` with responsive breakpoints (`ResponsiveValue`), and interactive draggable multi-pane `FluentSplitter`.
- **Combobox Suite:** `Combobox` (plain & icon-enriched), `ComboboxPopover`, `Select`, debounced async `Autocomplete`, `MultiSelect`, `Pill` / `PillGroup`, `TagsInput`, `Cascader`, `TreeSelect`, and configurable `PopoverWidth` (`Target`, `Auto`, `Px`, `MatchAnchor`).
- **Inputs & Pickers:** `PushButton` variants (Standard, Primary, Danger, Outlined, Toggle, Pill, Split, Progress), `SwitchButton`, tri-state `CheckBox`, `RadioButton`, horizontal/vertical/range `Slider`, `FluentSpinBox` (wheel scroll, keyboard input, decimals/comma), single/multi-line resizable `FluentTextInput`, numeric & alphanumeric `FluentPinInput`, native `FilePicker` / `FolderPicker`, `ShortcutPicker`, `ColorPicker` (2D SV canvas + alpha), `CalendarPicker`, `DatePicker`, and popup/inline `TimePicker`.
- **Navigation:** Animated spring-gliding `Pivot` (`pivot_bar`), `NavigationPanel` with optional scrolling and collapsed-mode floating submenu popups, `BreadcrumbBar`, `SegmentedWidget`, `TabBar`, `StepBar`, `StackedWidget`, and `CommandBar`.
- **Overlays & Feedback:** `LoadingOverlay`, `Popover`, component-anchored or cursor-following `Tooltip`, `RoundMenu` with cascading submenus, `Flyout`, `TeachingTip` with paired beak placement, blocking `MessageBox`, `InfoBar`, `InfoBadge`, smooth vector `ProgressBar` / `ProgressRing`, and animated progress `StateToolTip`.
- **Data Display, Media & Charts:** High-performance `FluentDataTable` (sorting, filtering, grouping, pagination, native `uniform_list` virtualization, Shift+Wheel horizontal scroll, inline editing, CSV/JSON export), `scrollable_virtualized_list`, `TreeView`, `Avatar`, `Gallery` / `ImageCarousel` / `FlipView`, multi-language syntax-highlighted selectable `FluentCodeView` (19 built-in languages + `CustomLanguageSpec` / `CustomTokenizer`), `MediaPlayer`, smooth vector `Charts` (Bar, Line, Gauge, Donut, Radar, Scatter), `ChatView`, and Windows 11 `SettingCards`.
- **Interactive Docs & Demo (`examples/demo`):** Standalone per-component interactive documentation app with live Properties inspector, styling tokens, live + typical Rust code tabs, and CLI flags (`--page`, `--theme`, `--backdrop`).
- **Versioning API:** Exported `VERSION`, `LibraryVersion`, `version()`, and `version_info()`.
