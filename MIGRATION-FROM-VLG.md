# Migrating RJS out of VLG

The independent crate no longer accepts a Tauri `AppHandle` and no longer calls VLG's `FileAPI`.

| Previous VLG API | Independent RJS API |
|---|---|
| `parse_resource(&app, absolute_resource_path)` | `parse_file(absolute_file_path)` |
| `parse_resource_json(&app, absolute_resource_path)` | `parse_file_json(absolute_file_path)` |
| `RjsDocument::main_json()` | `RjsDocument::main_json()` (unchanged) |

Example:

```rust
let json = rjs::parse_file_json("./res-dev/level/character-list.rjs")?;
```

The new API reads ordinary plaintext files. The caller supplies a real filesystem path; the runtime does not prepend a Tauri resource directory. Each import is resolved relative to the importing file, not relative to the process working directory. JSON and RJS files are read with `std::fs` as UTF-8 text.

To embed the runtime in a different application, depend on this crate and call `parse_file`, `parse_source`, or `parse_source_with_loader`. No Tauri feature flags or application-specific adapters are required.
