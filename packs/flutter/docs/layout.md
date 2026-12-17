# Widget composition and state

- Group code by feature under `lib/features/<feature>/`; screens live next to
  their widgets, controllers, and data access for that feature.
- Split screens into small widgets. Build methods contain only layout and
  wiring; extract anything that needs `if`, local state, or async work into
  its own widget.
- Prefer `StatelessWidget`; use `StatefulWidget` only for local ephemeral UI
  state. Shared state belongs in a controller or repository layer.
- Mark constructors `const` and fields `final`; pass data down and callbacks
  up.
- Do not call `setState` after an `await` without checking `mounted`.
- Use `Theme.of(context)` tokens for colors, spacing, and text styles instead
  of hardcoded values.
- Run `flutter analyze` before every commit; do not silence a lint without a
  comment on the line above explaining why.
