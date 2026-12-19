# Changelog

All notable changes to PadiBase will be documented in this file.

## [v0.1.3] - 2026-12-19

### Added
- **Physical Foreign Key Introspection on Sync (`src/core/db.rs`)**:
  - Added `introspect_physical_foreign_keys()` to detect physical database foreign keys during `sync_existing_tables()` across MySQL/MariaDB (`INFORMATION_SCHEMA.KEY_COLUMN_USAGE`), PostgreSQL (`information_schema`), and SQLite (`PRAGMA foreign_key_list`).
  - Added `apply_fk_to_schema_field()` to mark FK columns as `FieldType::Relation` with `options.targetTable`, `options.targetField`, and `options.sqlType = "FOREIGN KEY"` for both existing and newly synced tables.
  - Invalidated schema cache after updating FK metadata on existing tables.

### Changed
- **Frontend Refactor (`collection` → `table`) (`ui/src/`)**:
  - Renamed `useCollectionsStore` → `useTablesStore`, `sanitizeCollectionPayload` → `sanitizeTablePayload`, `collections` → `tables`, `activeCollection` → `activeTable`, `fetchCollections` → `fetchTables`, `selectCollection` → `selectTable`, `saveCollectionSchema` → `saveTableSchema`, `patchCollection` → `patchTable`, and `deleteCollection` → `deleteTable` across 12 UI files.
  - Renamed `ApiExportModal` prop `activeCollection` / `:active-collection` → `activeTable` / `:active-table`.
  - Centralized relation option normalization in `ui/src/stores/table.js`: legacy keys (`target_table`, `collectionId`, `collection_id`) are normalized into `options.targetTable` on load and stripped on read/save.
- **Sidebar Glass Effect (`ui/src/layouts/MainLayout.vue`)**:
  - Increased sidebar background opacity (`0.94`/`0.97` default, `0.95`/`0.98` on desktop hover) and reduced backdrop blur/saturation (`blur(12px) saturate(120%)`) for better menu readability.

### Fixed
- **Relation Display in Table Structure (`ui/src/pages/table/_structure.vue`)**:
  - Added fallback resolution for `targetTable` (case-insensitive name/ID matching) and `target_field`, plus a `(not found)` fallback option when a referenced table does not exist in `store.tables`.
  - Added `{ immediate: true }` on the `props.modelValue` watcher so structure fields initialize reliably on async modal mount.

## [v0.1.2] - 2026-12-18

### Changed
- Replaced `padiBase/ui` with the new Vite + Vue 3 + Buefy UI and updated build output (`outDir: '../src/ui/static'`, `emptyOutDir: true`).
- Updated GitHub Actions release workflow (`.github/workflows/release.yml`) to build the frontend with `npm run build`.
- Updated local scripts (`build.bat`, `dev.bat`) and bumped version to `0.1.2` in `Cargo.toml`, `Cargo.lock`, and `ui/package.json`.
