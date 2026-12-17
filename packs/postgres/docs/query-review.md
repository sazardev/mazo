# Query review

- Parameterize every query; never interpolate user input into SQL text.
- Select only the columns you need; avoid `SELECT *` in application queries.
- Index foreign keys and columns used in `WHERE`, `JOIN`, and `ORDER BY` on hot
  paths; compare `EXPLAIN (ANALYZE, BUFFERS)` output before and after adding an
  index.
- Watch for sequential scans on large tables, missing join indexes, and nested
  loops with high row estimates.
- Keep transactions short; never hold a transaction open while doing network
  or user-facing work.
- Use `RETURNING` for inserts and updates that need the generated row instead
  of a second round trip.
- Paginate large or infinite lists with keyset pagination
  (`WHERE id > $1 ORDER BY id LIMIT $2`), not `OFFSET`.
- Set a `statement_timeout` for request-scoped sessions or queries that can
  run long.
