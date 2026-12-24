# Gallery & Image Components

`gpui_fluent_widgets::components::gallery`

![Gallery & Masonry](../screenshots/gallery.png)

## Exports

- `GalleryItem` (`poster`, `with_image`, `with_tag`)
- `gallery_poster`, `image_card`, `image_gallery_grid`, `masonry_gallery`, `thumbnail_strip`, `image_carousel`, `image_lightbox`, `image_comparison_slider`, `image_magnifier`, `avatar_widget`, `avatar_picker`, `image_cropper_frame`

## Usage

```rust
masonry_gallery(
    t,
    "photos",
    &self.gallery_items,
    3,
    12.0,
    cx.listener(|this, id: &String, _, cx| {
        this.selected_id = Some(id.clone());
        this.lightbox_open = true;
        cx.notify();
    }),
)
```
