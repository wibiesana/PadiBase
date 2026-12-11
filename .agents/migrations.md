# PadiBase Schema Migrations (`padiBase migrate`)

> **Strictly Development-Only:** Refuses to run unless `APP_ENV` is `development`, `dev`, or `local`.

## Workflow

AI agents can create or update tables declaratively by generating a numbered JSON file in `./padi_migrations/*.json` and running `padiBase migrate`:

```bash
# 1. Generate a numbered migration file (e.g. ./padi_migrations/001_create_posts.json)
padiBase migrate make create_posts

#    Optional: override derived table name
padiBase migrate make add_blog_entries --table posts

# 2. Edit the generated JSON schema, then apply pending migrations
padiBase migrate

# 3. Re-apply already recorded migrations if needed
padiBase migrate --force
```

**What `padiBase migrate` does automatically:**
- Creates or alters the physical SQL table (SQLite, MySQL, MariaDB, PostgreSQL).
- Registers or updates collection metadata in `_collections`.
- Records the applied file in `_migrations`.
- Regenerates `.agents/` docs (`tables.md`, `AGENTS.md`, etc.) and `padi_functions/padibase.d.ts`.

**Default Access Rules** (when omitted on a new collection):
- `listRule`: `"public"`
- `viewRule`: `"public"`
- `createRule`, `updateRule`, `deleteRule`: `"@request.auth.id != \"\""`

## Supported Field Types

`text`, `number`, `bool`, `email`, `url`, `date`, `json`, `select`, `file`, `relation`

## Examples

### Example 1: Create a New Table with Relation (`./padi_migrations/001_create_posts.json`)

```json
{
  "name": "posts",
  "type": "base",
  "realtime": true,
  "blameable": true,
  "listRule": "public",
  "viewRule": "public",
  "createRule": "@request.auth.id != \"\"",
  "updateRule": "@request.auth.id = author_id || @request.auth.role = \"admin\"",
  "deleteRule": "@request.auth.role = \"admin\"",
  "schema": [
    { "name": "title", "type": "text", "required": true },
    { "name": "slug", "type": "text", "required": true, "unique": true },
    { "name": "is_published", "type": "bool" },
    { "name": "views", "type": "number" },
    { "name": "author_id", "type": "relation", "options": { "collectionId": "users" } }
  ]
}
```

### Example 2: Multi-Table Migration (`./padi_migrations/002_create_orders.json`)

You can also place an array of collections (or `{ "collections": [...] }`) in a single migration file:

```json
[
  {
    "name": "orders",
    "type": "base",
    "realtime": true,
    "schema": [
      { "name": "order_number", "type": "text", "required": true, "unique": true },
      { "name": "total", "type": "number", "required": true },
      { "name": "status", "type": "text" },
      { "name": "customer_id", "type": "relation", "options": { "collectionId": "users" } }
    ]
  },
  {
    "name": "order_items",
    "type": "base",
    "schema": [
      { "name": "order_id", "type": "relation", "required": true, "options": { "collectionId": "orders" } },
      { "name": "product_name", "type": "text", "required": true },
      { "name": "qty", "type": "number", "required": true },
      { "name": "price", "type": "number", "required": true }
    ]
  }
]
```
