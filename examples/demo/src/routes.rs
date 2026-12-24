#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum DemoPage {
    Home,
    // Window
    FramelessWindow,
    PopupWindow,
    // Layout
    Center,
    Flex,
    Group,
    Stack,
    Space,
    SimpleGrid,
    Grid,
    Splitter,
    // Combobox suite
    Autocomplete,
    Cascader,
    Combobox,
    ComboboxPopover,
    MultiSelect,
    Pill,
    Select,
    TagsInput,
    TreeSelect,
    // Inputs
    PushButton,
    SwitchButton,
    CheckBox,
    RadioButton,
    Slider,
    SpinBox,
    TextInput,
    PinInput,
    FilePicker,
    ShortcutPicker,
    ColorPicker,
    // Date & Time
    CalendarPicker,
    DatePicker,
    TimePicker,
    // Navigation
    Pivot,
    BreadcrumbBar,
    SegmentedWidget,
    TabBar,
    StepBar,
    StackedWidget,
    CommandBar,
    // Overlays
    LoadingOverlay,
    Popover,
    Tooltip,
    RoundMenu,
    Flyout,
    TeachingTip,
    MessageBox,
    // Feedback & Status
    InfoBar,
    InfoBadge,
    ProgressBar,
    StateToolTip,
    // Data Display
    DataTable,
    VirtualizedList,
    TreeView,
    Avatar,
    Gallery,
    ImageCarousel,
    FlipView,
    CodeView,
    // Media & Charts
    MediaPlayer,
    Charts,
    ChatView,
    // Settings & Theme
    SettingCards,
    ThemeAndSkins,
}

impl DemoPage {
    pub(crate) fn route_key(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::FramelessWindow => "frameless-window",
            Self::PopupWindow => "popup-window",
            Self::Center => "center",
            Self::Flex => "flex",
            Self::Group => "group",
            Self::Stack => "stack",
            Self::Space => "space",
            Self::SimpleGrid => "simple-grid",
            Self::Grid => "grid",
            Self::Splitter => "splitter",
            Self::Autocomplete => "autocomplete",
            Self::Cascader => "cascader",
            Self::Combobox => "combobox",
            Self::ComboboxPopover => "combobox-popover",
            Self::MultiSelect => "multi-select",
            Self::Pill => "pill",
            Self::Select => "select",
            Self::TagsInput => "tags-input",
            Self::TreeSelect => "tree-select",
            Self::PushButton => "push-button",
            Self::SwitchButton => "switch-button",
            Self::CheckBox => "check-box",
            Self::RadioButton => "radio-button",
            Self::Slider => "slider",
            Self::SpinBox => "spin-box",
            Self::TextInput => "text-input",
            Self::PinInput => "pin-input",
            Self::FilePicker => "file-picker",
            Self::ShortcutPicker => "shortcut-picker",
            Self::ColorPicker => "color-picker",
            Self::CalendarPicker => "calendar-picker",
            Self::DatePicker => "date-picker",
            Self::TimePicker => "time-picker",
            Self::Pivot => "pivot",
            Self::BreadcrumbBar => "breadcrumb-bar",
            Self::SegmentedWidget => "segmented-widget",
            Self::TabBar => "tab-bar",
            Self::StepBar => "step-bar",
            Self::StackedWidget => "stacked-widget",
            Self::CommandBar => "command-bar",
            Self::LoadingOverlay => "loading-overlay",
            Self::Popover => "popover",
            Self::Tooltip => "tooltip",
            Self::RoundMenu => "round-menu",
            Self::Flyout => "flyout",
            Self::TeachingTip => "teaching-tip",
            Self::MessageBox => "message-box",
            Self::InfoBar => "info-bar",
            Self::InfoBadge => "info-badge",
            Self::ProgressBar => "progress-bar",
            Self::StateToolTip => "state-tooltip",
            Self::DataTable => "data-table",
            Self::VirtualizedList => "virtualized-list",
            Self::TreeView => "tree-view",
            Self::Avatar => "avatar",
            Self::Gallery => "gallery",
            Self::ImageCarousel => "image-carousel",
            Self::FlipView => "flip-view",
            Self::CodeView => "code-view",
            Self::MediaPlayer => "media-player",
            Self::Charts => "charts",
            Self::ChatView => "chat-view",
            Self::SettingCards => "setting-cards",
            Self::ThemeAndSkins => "theme-and-skins",
        }
    }

    pub(crate) fn from_route(key: &str) -> Option<Self> {
        Some(match key {
            "home" => Self::Home,
            "frameless-window" => Self::FramelessWindow,
            "popup-window" => Self::PopupWindow,
            "center" => Self::Center,
            "flex" => Self::Flex,
            "group" => Self::Group,
            "stack" => Self::Stack,
            "space" => Self::Space,
            "simple-grid" => Self::SimpleGrid,
            "grid" => Self::Grid,
            "splitter" => Self::Splitter,
            "autocomplete" => Self::Autocomplete,
            "cascader" => Self::Cascader,
            "combobox" => Self::Combobox,
            "combobox-popover" => Self::ComboboxPopover,
            "multi-select" => Self::MultiSelect,
            "pill" => Self::Pill,
            "select" => Self::Select,
            "tags-input" => Self::TagsInput,
            "tree-select" => Self::TreeSelect,
            "push-button" => Self::PushButton,
            "switch-button" => Self::SwitchButton,
            "check-box" => Self::CheckBox,
            "radio-button" => Self::RadioButton,
            "slider" => Self::Slider,
            "spin-box" => Self::SpinBox,
            "text-input" => Self::TextInput,
            "pin-input" => Self::PinInput,
            "file-picker" => Self::FilePicker,
            "shortcut-picker" => Self::ShortcutPicker,
            "color-picker" => Self::ColorPicker,
            "calendar-picker" => Self::CalendarPicker,
            "date-picker" => Self::DatePicker,
            "time-picker" => Self::TimePicker,
            "pivot" => Self::Pivot,
            "breadcrumb-bar" => Self::BreadcrumbBar,
            "segmented-widget" => Self::SegmentedWidget,
            "tab-bar" => Self::TabBar,
            "step-bar" => Self::StepBar,
            "stacked-widget" => Self::StackedWidget,
            "command-bar" => Self::CommandBar,
            "loading-overlay" => Self::LoadingOverlay,
            "popover" => Self::Popover,
            "tooltip" => Self::Tooltip,
            "round-menu" => Self::RoundMenu,
            "flyout" => Self::Flyout,
            "teaching-tip" => Self::TeachingTip,
            "message-box" => Self::MessageBox,
            "info-bar" => Self::InfoBar,
            "info-badge" => Self::InfoBadge,
            "progress-bar" => Self::ProgressBar,
            "state-tooltip" => Self::StateToolTip,
            "data-table" => Self::DataTable,
            "virtualized-list" => Self::VirtualizedList,
            "tree-view" => Self::TreeView,
            "avatar" => Self::Avatar,
            "gallery" => Self::Gallery,
            "image-carousel" => Self::ImageCarousel,
            "flip-view" => Self::FlipView,
            "code-view" => Self::CodeView,
            "media-player" => Self::MediaPlayer,
            "charts" => Self::Charts,
            "chat-view" => Self::ChatView,
            "setting-cards" => Self::SettingCards,
            "theme-and-skins" => Self::ThemeAndSkins,
            _ => return None,
        })
    }

    pub(crate) fn group_key(self) -> Option<&'static str> {
        Some(match self {
            Self::Home => return None,
            Self::FramelessWindow | Self::PopupWindow => "grp-window",
            Self::Center
            | Self::Flex
            | Self::Group
            | Self::Stack
            | Self::Space
            | Self::SimpleGrid
            | Self::Grid
            | Self::Splitter => "grp-layout",
            Self::Autocomplete
            | Self::Cascader
            | Self::Combobox
            | Self::ComboboxPopover
            | Self::MultiSelect
            | Self::Pill
            | Self::Select
            | Self::TagsInput
            | Self::TreeSelect => "grp-combobox",
            Self::PushButton
            | Self::SwitchButton
            | Self::CheckBox
            | Self::RadioButton
            | Self::Slider
            | Self::SpinBox
            | Self::TextInput
            | Self::PinInput
            | Self::FilePicker
            | Self::ShortcutPicker
            | Self::ColorPicker => "grp-inputs",
            Self::CalendarPicker | Self::DatePicker | Self::TimePicker => "grp-datetime",
            Self::Pivot
            | Self::BreadcrumbBar
            | Self::SegmentedWidget
            | Self::TabBar
            | Self::StepBar
            | Self::StackedWidget
            | Self::CommandBar => "grp-nav",
            Self::LoadingOverlay
            | Self::Popover
            | Self::Tooltip
            | Self::RoundMenu
            | Self::Flyout
            | Self::TeachingTip
            | Self::MessageBox => "grp-overlays",
            Self::InfoBar | Self::InfoBadge | Self::ProgressBar | Self::StateToolTip => {
                "grp-feedback"
            }
            Self::DataTable
            | Self::VirtualizedList
            | Self::TreeView
            | Self::Avatar
            | Self::Gallery
            | Self::ImageCarousel
            | Self::FlipView
            | Self::CodeView => "grp-data",
            Self::MediaPlayer | Self::Charts | Self::ChatView => "grp-media",
            Self::SettingCards | Self::ThemeAndSkins => "grp-settings",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ActivePopover {
    RoundMenu,
    SplitBtnMenu,
    Flyout,
    TeachingTip,
    CmdOverflow,
    SpinPresets,
    Calendar,
    PickerPanel,
    TimePickerPanel,
    ColorDialog,
    ColorPalette,
    Volume,
    FluentPopover,
    Autocomplete,
    Cascader,
    ComboboxPrimitive,
    ComboboxRich,
    ComboboxPopover,
    MultiSelect,
    Select,
    TagsInput,
    TreeSelect,
}

impl ActivePopover {
    pub(crate) fn anchor_key(self) -> &'static str {
        match self {
            Self::RoundMenu => "pop-round-menu",
            Self::SplitBtnMenu => "pop-split-btn-menu",
            Self::Flyout => "pop-flyout",
            Self::TeachingTip => "pop-teaching-tip",
            Self::CmdOverflow => "pop-cmd-overflow",
            Self::SpinPresets => "pop-spin-presets",
            Self::Calendar => "pop-calendar",
            Self::PickerPanel => "pop-picker-panel",
            Self::TimePickerPanel => "pop-time-picker",
            Self::ColorDialog => "pop-color-dialog",
            Self::ColorPalette => "pop-color-palette",
            Self::Volume => "pop-volume",
            Self::FluentPopover => "pop-fluent-popover",
            Self::Autocomplete => "pop-autocomplete",
            Self::Cascader => "pop-cascader",
            Self::ComboboxPrimitive => "pop-cb-prim",
            Self::ComboboxRich => "pop-cb-rich",
            Self::ComboboxPopover => "pop-cb-popover",
            Self::MultiSelect => "pop-multi-select",
            Self::Select => "pop-select",
            Self::TagsInput => "pop-tags-input",
            Self::TreeSelect => "pop-tree-select",
        }
    }
}
