## ADDED Requirements

### Requirement: Frame header

The codec SHALL write and read a 16-byte header of magic `SPLH`, u16 version 20, u16 frame type and u64 payload length, little-endian.

#### Scenario: A frame of another version is refused

- **WHEN** the decoder reads a header whose version field is 19
- **THEN** it returns an unsupported-version error and yields no frame

### Requirement: Golden frames

For every frame in upstream's golden fixture whose type Phase 1 encodes or decodes, the codec SHALL reproduce the fixture bytes exactly.

#### Scenario: Decoding and re-encoding a golden client frame

- **WHEN** the codec decodes a Request, Cancel, Stop, StatusRequest or ReleaseRequest frame from the fixture and encodes the result
- **THEN** the bytes equal the fixture bytes

#### Scenario: Decoding a golden event

- **WHEN** the codec decodes each event frame in the fixture
- **THEN** every one decodes without error and its fixed fields equal the values the fixture names

### Requirement: Incremental decoding

The decoder SHALL accept input split at any byte boundary and yield the same frames as when given the input whole.

#### Scenario: A frame arrives one byte at a time

- **WHEN** the bytes of two consecutive event frames are fed singly
- **THEN** exactly two frames are yielded, equal to those decoded from the whole input

### Requirement: Bounded payloads

The decoder SHALL refuse a payload length outside the bounds for its frame type before allocating memory for it.

#### Scenario: An oversized length is refused

- **WHEN** a Tokens header declares a payload longer than 16 + 4096 x 4 bytes
- **THEN** the decoder returns a frame-too-large error

### Requirement: No transport or HTTP knowledge

`splash-protocol` SHALL NOT perform I/O and SHALL NOT depend on Tokio or any HTTP crate.

#### Scenario: The crate is a pure codec

- **WHEN** a reader inspects its manifest
- **THEN** its dependencies are `bytes`, `serde`, `serde_json` and `thiserror` only
