gpui: `PlatformAtlas` implementations must now implement `get_or_update_with` so streaming images can reuse a stable image id while monotonic content versions refresh the same atlas allocation. [Implement versioned atlas updates](#migration).

## Implement versioned atlas updates

Custom atlas implementations previously only needed `get_or_insert` and `remove`. Implement `get_or_update_with` as well. The method must return the cached tile when both the key and content version match, upload in place when the version changes but the size is unchanged, and reallocate when the size changes or the old entry was removed. A failed upload must not discard the last valid versioned tile.

Applications producing video or other streaming images should stop constructing a fresh image id for every frame. Create or choose a stable id with `RenderImage::new_image_id()`, increment the content version only when the pixels change, and construct the image with `RenderImage::from_frames_with_id`:

```rust
let image_id = RenderImage::new_image_id();
let content_version = 1;
let image = RenderImage::from_frames_with_id(image_id, content_version, frames);
```

Keep the same `image_id` while the stream identity is unchanged. Reusing the id with unchanged content is a cache hit; increasing `content_version` updates the same allocation when dimensions are unchanged.
