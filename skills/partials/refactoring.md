## Planned refactor scope

- For a scheduled point use its assigned brief or the relevant step in `Çalışma sırası`. Match every full work ID and retain the recorded base, including earlier committed Green changes. A standalone request needs only its agreed scope and a pre-change baseline.
- **Read scope** — Follow the affected behavior through related project code and tests, including callers and dependencies outside the write scope. Respect explicit read limits. When working from a scoped brief, use its supplied rules and evidence without opening plans, decision files or external sources.
- **Write scope** — In a scoped assignment edit only assigned files or symbols. Report blocked checks, missing evidence or needed changes outside the assignment to the owner. Leave shared boxes untouched. Commit scoped edits as `refactor(<scope>): ...` under the applicable commit policy.
- In read-only audit mode for a wide group refactor (5+ files), inspect the scoped code and tests without editing files and return ranked, behavior-preserving findings with exact paths, line ranges, concrete smells and proposed fixes for the orchestrator to filter and partition.
- Apply the language additions to their matching criteria. Include FIRST and preservation of defect detection in the test assessment. Verify affected tests and the project's check for whole changed units, including tests, across the recorded range. Fix warnings or justify a narrow, approved exception.
- Record the tested revision, scope and evidence for each criterion. Leave completion and integration to the assigned owner.
