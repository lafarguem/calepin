# Calepin

Notes and whiteboards for macOS and Android. `core` holds all logic in Rust; `mac` and `android` only draw and forward input.

Before changing anything the user sees, read [DESIGN.md](DESIGN.md) and follow it.

## Rules

1. Simple: write the least code that does today's job. No options, layers or parameters without a current use.
2. Factorized: each fact and behaviour lives in one place. Anything both apps need goes in `core`.
3. Unambiguous: names say exactly what a thing is or does, units included. Make invalid states impossible with types rather than checking for them.
4. No comments. Rename or restructure instead. The one exception is `// WHY: `, on a single line, for an outside constraint the code cannot express. Never trust a comment over the code.
5. Useful tests only: each test protects behaviour a user would notice breaking, through the smallest public interface that shows it. No tests for getters, constants, mocks or implementation details. Before keeping a test, break the code and see it fail.
6. Never silence a check. Fix the code, or ask the owner to change the rule.

## Commands

- `cargo xtask setup` once per clone, to run the checks before every commit and build the Mac app before every push
- `cargo xtask check` before calling any work done
- `cargo xtask mac` builds `target/Calepin.app`
- `cargo xtask android` builds `android/app/build/outputs/apk/release/app-release.apk`
