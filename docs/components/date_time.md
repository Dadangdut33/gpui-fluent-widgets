# Date & Time Pickers

`gpui_fluent_widgets::components::date_time`

![CalendarPicker](../screenshots/datetime-calendar.png)

## Exports

- **Calendar:** `CalendarViewMode` (`Day`, `Month`, `Year`), `calendar_view`, `calendar_drilldown_view`, `calendar_picker_trigger`, `days_in_month`, `shift_date`
- **Date Picker:** `DateFormat` (`Ymd`, `Mdy`, `Dmy`), `format_date`, `date_picker_row`, `picker_panel`, `cycle_list_widget`
- **Time Picker:** `time_picker_trigger`, `time_picker_panel` (floating wheel-column popup with 12h AM/PM & 24h), `time_picker_row` (inline), `date_time_edit`

## Usage

```rust
// Popup TimePicker trigger + floating wheel panel
popover_anchor(
    &self.popups.anchors,
    "time-picker",
    time_picker_trigger(t, "tp", self.hour, self.minute, self.use_am_pm, on_toggle),
);

time_picker_panel(
    t, "tp-panel", self.draft_hour, self.draft_minute, self.use_am_pm,
    on_draft_change, on_apply, on_cancel,
)
```
