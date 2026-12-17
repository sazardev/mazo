# Migrations

- Every schema change ships as a new migration file. Never edit or reorder
  migrations that have already been applied to a shared database.
- Name migrations with a sortable prefix and a verb:
  `20260117_add_invoices_table.sql`, or the timestamp format your migration
  tool uses.
- Wrap DDL in a transaction when the engine allows it (`BEGIN; ... COMMIT;`),
  and keep data backfills in separate migrations from schema changes.
- Adding a `NOT NULL` column to a large table: add it nullable, backfill in
  batches, then add the constraint in a later migration.
- Create indexes concurrently on large production tables
  (`CREATE INDEX CONCURRENTLY`) outside a transaction block.
- Every migration is reversible in practice: write the down path or document
  why it is forward-only.
- Verify with `psql "$DATABASE_URL" -f migrations/<file>.sql` on a scratch
  database, then list the resulting tables with
  `psql "$DATABASE_URL" -c '\dt'`.
