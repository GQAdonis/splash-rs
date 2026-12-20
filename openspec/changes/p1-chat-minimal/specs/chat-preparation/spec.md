## ADDED Requirements

### Requirement: Prompt preparation

The chat layer SHALL render a text conversation with the model's own chat template and encode it to the token ids the engine receives.

#### Scenario: A conversation becomes a prompt

- **WHEN** a system message and a user message are prepared for Qwen4-35B-A3B
- **THEN** the result is a non-empty list of token ids below the vocabulary size, ending with the template's generation prompt

### Requirement: Message text stays text

Text supplied in a message SHALL NOT be encoded as a special token, whatever characters it contains.

#### Scenario: A message quotes a control token

- **WHEN** a user message contains the literal text of one of the tokenizer's special tokens
- **THEN** no token id of that special token appears in the part of the prompt that encodes the message

### Requirement: Streaming decode

The decoder SHALL return valid UTF-8 text for token batches and SHALL NOT split a character across two outputs.

#### Scenario: A character spans two batches

- **WHEN** the tokens of a multi-byte character arrive in two batches
- **THEN** the first output omits the character and the second contains it whole

### Requirement: Tokenizer matches the engine

The chat layer SHALL refuse to serve when the tokenizer holds a token id that is not below the vocabulary size in the engine's Ready.

#### Scenario: A tokenizer larger than the engine

- **WHEN** the tokenizer's vocabulary size is greater than the engine's
- **THEN** start-up fails with an error naming both sizes

#### Scenario: The Qwen4 tokenizer and engine

- **WHEN** the tokenizer holds 248077 ids and the engine reports a vocabulary size of 248320
- **THEN** start-up succeeds

### Requirement: Unsupported fields are refused

A request that uses tools, structured output, images or reasoning controls SHALL be refused with an error naming the field.

#### Scenario: A request carries tools

- **WHEN** a chat request includes a `tools` array
- **THEN** preparation fails with an unsupported-field error naming `tools`
