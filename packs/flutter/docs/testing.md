# Widget and unit tests

- Widget tests live in `test/` and end in `_test.dart`. Use `testWidgets` and
  `tester.pumpWidget`.
- Prefer finding widgets by `Key` in tests (`find.byKey(const Key('submit'))`);
  text finders break on copy changes and localization.
- Use `pump()` for a single frame and `pumpAndSettle()` only when an animation
  or navigation is expected to finish; it times out on endless animations.
- One behavior per test, with a descriptive name:
  `shows validation error when email is empty`.
- Use `tester.runAsync` only for real async work such as file or network I/O;
  fake repositories for everything else.
- Golden tests are for stable, intentional visuals only; keep them few and
  generate them on the same platform CI uses.
- Scope a run to one file: `flutter test test/features/login/login_page_test.dart`.
- Pure Dart logic (formatters, validators, models) is tested without widgets
  using `test()` from `package:test` or `flutter_test`.
