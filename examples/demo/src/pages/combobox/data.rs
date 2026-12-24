use gpui_fluent_widgets::prelude::*;

/// Plain text-only options with no icons, groups, or subtitles (standard combobox default).
pub(crate) fn demo_plain_combobox_options() -> Vec<ComboboxOption> {
    vec![
        ComboboxOption::new("rust", "Rust"),
        ComboboxOption::new("zig", "Zig"),
        ComboboxOption::new("cpp", "C++23"),
        ComboboxOption::new("ts", "TypeScript"),
        ComboboxOption::new("swift", "Swift"),
        ComboboxOption::new("python", "Python"),
        ComboboxOption::new("go", "Go"),
        ComboboxOption::new("cobol", "COBOL (Legacy)").disabled(true),
    ]
}

/// Rich grouped options with icons and subtitles.
pub(crate) fn demo_combobox_options() -> Vec<ComboboxOption> {
    vec![
        ComboboxOption::new("rust", "Rust")
            .with_group("Systems")
            .with_description("Memory-safe systems language")
            .with_icon("cpu"),
        ComboboxOption::new("zig", "Zig")
            .with_group("Systems")
            .with_description("Comptime & explicit allocation")
            .with_icon("zap"),
        ComboboxOption::new("cpp", "C++23")
            .with_group("Systems")
            .with_description("ISO high-performance systems")
            .with_icon("terminal"),
        ComboboxOption::new("ts", "TypeScript")
            .with_group("Web & UI")
            .with_description("Typed JavaScript for web apps")
            .with_icon("code"),
        ComboboxOption::new("swift", "Swift")
            .with_group("Web & UI")
            .with_description("Native UI & server language")
            .with_icon("sparkles"),
        ComboboxOption::new("python", "Python")
            .with_group("Data & AI")
            .with_description("Machine learning & scripting")
            .with_icon("bot"),
        ComboboxOption::new("go", "Go")
            .with_group("Backend")
            .with_description("Concurrent cloud services")
            .with_icon("cloud"),
        ComboboxOption::new("cobol", "COBOL (Legacy)")
            .with_group("Backend")
            .disabled(true),
    ]
}

/// Richer catalog queried asynchronously by the debounced Autocomplete demo.
pub(crate) fn demo_autocomplete_catalog() -> Vec<ComboboxOption> {
    vec![
        ComboboxOption::new("rust", "Rust")
            .with_description("Memory-safe systems programming language"),
        ComboboxOption::new("gpui", "GPUI 0.3")
            .with_description("GPU-accelerated desktop UI framework"),
        ComboboxOption::new("tokio", "Tokio")
            .with_description("Asynchronous Rust runtime"),
        ComboboxOption::new("serde", "Serde")
            .with_description("Zero-copy serialization framework"),
        ComboboxOption::new("wgpu", "WGPU")
            .with_description("Cross-platform safe graphics API"),
        ComboboxOption::new("directx", "DirectX 11")
            .with_description("Windows hardware graphics pipeline"),
        ComboboxOption::new("vulkan", "Vulkan")
            .with_description("Low-overhead cross-platform GPU API"),
        ComboboxOption::new("metal", "Metal")
            .with_description("Hardware-accelerated rendering"),
        ComboboxOption::new("ts", "TypeScript")
            .with_description("Statically typed JavaScript"),
        ComboboxOption::new("wasm", "WebAssembly")
            .with_description("Portable binary compilation target"),
        ComboboxOption::new("sqlite", "SQLite")
            .with_description("Embedded relational SQL engine"),
        ComboboxOption::new("duckdb", "DuckDB")
            .with_description("In-process analytical SQL database"),
        ComboboxOption::new("polars", "Polars")
            .with_description("Fast Rust DataFrames library"),
        ComboboxOption::new("axum", "Axum")
            .with_description("Ergonomic async web framework"),
        ComboboxOption::new("python", "Python")
            .with_description("General-purpose & AI scripting"),
        ComboboxOption::new("zig", "Zig")
            .with_description("Minimal systems language with comptime"),
    ]
}

pub(crate) fn demo_cascader_tree() -> Vec<CascaderNode> {
    vec![
        CascaderNode::branch(
            "asia",
            "Asia",
            vec![
                CascaderNode::branch(
                    "jp",
                    "Japan",
                    vec![
                        CascaderNode::leaf("tokyo", "Tokyo"),
                        CascaderNode::leaf("osaka", "Osaka"),
                        CascaderNode::leaf("kyoto", "Kyoto"),
                    ],
                ),
                CascaderNode::branch(
                    "id",
                    "Indonesia",
                    vec![
                        CascaderNode::leaf("jakarta", "Jakarta"),
                        CascaderNode::leaf("bandung", "Bandung"),
                        CascaderNode::leaf("bali", "Denpasar"),
                    ],
                ),
                CascaderNode::branch(
                    "sg",
                    "Singapore",
                    vec![CascaderNode::leaf("sg-central", "Central Region")],
                ),
            ],
        ),
        CascaderNode::branch(
            "eu",
            "Europe",
            vec![
                CascaderNode::branch(
                    "de",
                    "Germany",
                    vec![
                        CascaderNode::leaf("berlin", "Berlin"),
                        CascaderNode::leaf("munich", "Munich"),
                    ],
                ),
                CascaderNode::branch(
                    "fr",
                    "France",
                    vec![
                        CascaderNode::leaf("paris", "Paris"),
                        CascaderNode::leaf("lyon", "Lyon"),
                    ],
                ),
            ],
        ),
        CascaderNode::branch(
            "na",
            "North America",
            vec![
                CascaderNode::branch(
                    "us",
                    "United States",
                    vec![
                        CascaderNode::leaf("sf", "San Francisco"),
                        CascaderNode::leaf("nyc", "New York"),
                        CascaderNode::leaf("seattle", "Seattle"),
                    ],
                ),
                CascaderNode::branch(
                    "ca",
                    "Canada",
                    vec![
                        CascaderNode::leaf("toronto", "Toronto"),
                        CascaderNode::leaf("vancouver", "Vancouver"),
                    ],
                ),
            ],
        ),
    ]
}

pub(crate) fn demo_tree_select_nodes() -> Vec<TreeSelectNode> {
    vec![
        TreeSelectNode::branch(
            "crates",
            "crates/",
            vec![TreeSelectNode::branch(
                "gpui-fluent",
                "gpui-fluent-widgets",
                vec![
                    TreeSelectNode::leaf("popover.rs", "popover.rs").with_icon("code"),
                    TreeSelectNode::leaf("data_table.rs", "data_table.rs").with_icon("code"),
                    TreeSelectNode::leaf("combobox_kit.rs", "combobox_kit.rs").with_icon("code"),
                    TreeSelectNode::leaf("splitter.rs", "splitter.rs").with_icon("code"),
                ],
            )],
        ),
        TreeSelectNode::branch(
            "examples",
            "examples/",
            vec![
                TreeSelectNode::leaf("demo-main", "demo/src/main.rs").with_icon("file"),
                TreeSelectNode::leaf("doc-kit", "demo/src/doc_kit.rs").with_icon("file"),
            ],
        ),
        TreeSelectNode::leaf("cargo-toml", "Cargo.toml").with_icon("settings"),
    ]
}
