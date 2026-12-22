### Objects and data structures

- Use a plain data structure when callers only need values. A data transfer object (DTO) can carry fields across a boundary. Map it to domain values where the external representation or validation rules differ. Keep transport details there.
- Place decisions with the object or module that owns the rules. For example, ask an order to cancel itself. A caller that reads the status and then sets it to cancelled can bypass the cancellation policy.
- Expose only the queries and updates callers need. Prefer immutable values. Check that getters, setters and references to mutable collections cannot bypass the rules.
- Convert untrusted input at the owning boundary. Apply the same constraints to alternate constructors, deserialization and updates. Let downstream code rely on the validated value.
