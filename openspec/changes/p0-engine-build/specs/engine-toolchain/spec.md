## ADDED Requirements

### Requirement: Toolchain record

The project SHALL record, in `docs/decisions/0001-toolchain.md`, the tool versions, engine commit and commands that produced the engine build used for Phase 0.

#### Scenario: A reader reproduces the build

- **WHEN** a maintainer reads the toolchain record on the target Mac
- **THEN** it names macOS, Xcode, Metal Toolchain and cargo versions, the engine commit `4e1b206c`, the checkout path and each build command in order

### Requirement: Vendored engine stays unchanged

Building the engine SHALL NOT change any file tracked under `vendor/splash`.

#### Scenario: Build leaves the submodule clean

- **WHEN** the engine build has finished
- **THEN** `git -C vendor/splash status --porcelain` prints nothing and the submodule commit is still `4e1b206c`
