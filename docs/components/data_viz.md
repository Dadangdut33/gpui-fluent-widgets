# Data Visualization & Chat

`gpui_fluent_widgets::components::data_viz`

![Smooth Vector Charts](../screenshots/charts.png)

## Exports

- **Charts:** `ChartPoint`, `bar_chart`, `line_chart`, `donut_chart`, `gauge_chart`, `scatter_chart`, `radar_chart`, `segmented_breakdown_bar`, `audio_waveform_widget`
- **Chat:** `ChatRole`, `ChatMessage`, `chat_message_bubble`, `chat_message_bubble_with_copy`, `chat_widget`

## Notes

- All cartesian and radial charts paint natively with GPUI `PathBuilder` anti-aliased vector strokes (`arc_to` + `StrokeOptions`) — zero external charting dependencies and silky-smooth arcs at any DPI.
- `ChatMessage { streaming: true, .. }` renders an animated typing indicator inside the assistant bubble.
