# Spec Delta

## REMOVED Requirements

### Requirement: Standard-library only
**Reason**: The `xor` crate is deleted (remove-xor); nothing depends on it.
**Migration**: None. The standard-library-only rule for Stage 1 still applies to `mnist`.

### Requirement: Reproducible initialisation
**Reason**: The `xor` crate is deleted (remove-xor).
**Migration**: None. `mnist` keeps its own seeded initialisation and tests.

### Requirement: Correct backpropagation
**Reason**: The `xor` crate is deleted (remove-xor).
**Migration**: None. `mnist` keeps a numerical gradient check of its backward pass.

### Requirement: Learns XOR
**Reason**: The `xor` crate is deleted (remove-xor).
**Migration**: None.
