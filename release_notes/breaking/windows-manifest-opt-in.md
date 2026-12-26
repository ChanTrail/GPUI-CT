gpui_platform_windows: Stop force-enabling `windows-manifest` through the crate's default features and through `gpui_platform`. Applications that do not provide their own process manifest must opt in explicitly. [Enable the Windows manifest when needed](#migration).

## Enable the Windows manifest when needed

A process manifest is application-level configuration. Applications that already embed a manifest need no migration; leaving the library manifest disabled avoids duplicate-manifest link errors.

Applications that relied on GPUI's embedded manifest should enable it explicitly through the Windows platform crate:

```toml
gpui_platform_windows = { version = "...", features = ["windows-manifest"] }
```

If the application depends only on `gpui_platform`, add the direct feature edge above or provide an application manifest resource instead.
