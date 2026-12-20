## ADDED Requirements

### Requirement: Inventory covers the pinned Python

`docs/discovery/python-inventory.md` SHALL list every Python module under `server/` and `install/` at the pinned commit with its responsibility.

#### Scenario: Four responsibilities are located

- **WHEN** a maintainer looks for tokenization, sampling, image preprocessing and weight conversion
- **THEN** each has a named file and function, or is marked not found

### Requirement: Fork differences are recorded

The inventory SHALL list Python files that differ between upstream 1.8.2 and the pinned commit.

#### Scenario: No Python differences

- **WHEN** the two trees have identical Python
- **THEN** the inventory says so
