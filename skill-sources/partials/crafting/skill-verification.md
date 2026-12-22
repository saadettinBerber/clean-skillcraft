## Verify the composition

- Add or adapt tests for changed ownership and boundaries. Check that affected skills inherit each shared block once and unrelated skills stay unchanged. Cover new outputs in the generator fixtures and installation test.
- Regenerate with `cargo run --locked -- generate`. Inspect the diff against the intended consumers. Each generated skill must stand alone. Fix discrepancies in the maintained sources.
- Run `cargo run --locked -- generate --check` and `cargo test --locked`. For packaging changes, run `cargo run --locked -- install --skills-dir <temporary-directory>` and inspect the installed files.
- Try a representative request and one meant for a neighboring skill. Check that the name, description, steps and stopping point agree. Automated checks cannot judge whether a name conveys the right purpose.
- Update the source map and skill catalog when the composition or public surface changes. Report verification results and any remaining gaps.
