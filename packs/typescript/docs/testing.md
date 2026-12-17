# Testing with Vitest

- Put unit tests next to the code as `name.test.ts`; integration tests live in
  `tests/` or next to the feature they exercise.
- Test behavior through the public function or component API, not private
  helpers or implementation details.
- Use `describe` for the unit and `it` for the behavior; names read like
  sentences: `it('rejects an expired token')`.
- Prefer `toEqual` for values and `toMatchInlineSnapshot` only for small,
  stable output.
- Mock network and time at the boundary (`vi.stubGlobal('fetch', ...)`,
  `vi.useFakeTimers()`); restore mocks in `afterEach`.
- Always await async assertions and return or await promises from tests;
  floating promises hide failures.
- Run `pnpm exec vitest run` in CI and `pnpm exec vitest` locally for watch
  mode.
