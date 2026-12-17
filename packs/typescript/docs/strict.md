# Strict TypeScript

- Enable `"strict": true` plus `noUncheckedIndexedAccess`,
  `exactOptionalPropertyTypes`, and `noImplicitOverride` in `tsconfig.json`.
- Do not use `any`. When the shape is truly unknown, use `unknown` and narrow
  it; document any `as` assertion with a comment on the line above.
- Validate untrusted input (HTTP bodies, environment variables, files,
  storage) once at the boundary with a schema parser, then work with typed
  values inside.
- Prefer `type` for unions and function signatures; use `interface` for
  extendable object shapes.
- Use `import type` for type-only imports and avoid barrel files that create
  import cycles.
- Exhaustive switches on unions end in a `never` check so new variants fail at
  compile time:

```ts
default: {
  const _exhaustive: never = value;
  return _exhaustive;
}
```

- Keep a shared base `tsconfig.json`; per-package configs only add paths and
  environment types.
