# Documentation Writing Guide

Use this guide for new or revised English technical documentation.
The initial examples are `DEVELOPMENT.md`, `INTEGRATION_NOTES.md`, and `MOBILE_EVALUATION.md`.

This project uses selected principles from [ASD-STE100 Issue 9](https://www.asd-ste100.org/assets/files/ASD-STE100_ISSUE9.pdf).
The policy is STE-inspired; it does not claim ASD-STE100 compliance or a compliance percentage.
Full STE also controls vocabulary. Its [official guidance](https://www.asd-ste100.org/STE_faq.html) permits subject-specific technical terms.

## Instructions

- Start steps with direct commands, such as “Copy”, “Compare”, or “Run”.
- Give each action its own sentence. Use numbered steps when order matters.
- Put required conditions before the action: “If R8 is enabled, keep the generated binding classes.”
- State prerequisites before the steps. Give file paths, option names, and expected results where needed.
- Keep explanations separate from task steps. Place required actions in the procedure, rather than hiding them in notes.

For example, replace “Copy the library and install the bindings, then run the fixtures” with:

1. Copy the native library.
2. Install the matching generated bindings.
3. Run the shared fixtures.

The actual procedure must also identify the files and destinations.

## Explanations and Terminology

- Keep each paragraph on one topic.
- Prefer active sentences with a named actor or component.
- Use 20 words for procedural sentences and 25 for descriptive sentences as review targets.
  Keep a longer sentence when splitting it would obscure an essential relationship.
- Define technical terms at first use or link to the [glossary](GLOSSARY.md).
- Use the same term for the same concept. Avoid vague qualifiers such as “stable-ish”.
- Preserve uncertainty and scope. “No supported analysis” does not mean “incorrect spelling”.

These sentence targets adapt STE Sections 5 and 6. They are advisory, not CI limits.
This policy does not enforce the full STE dictionary or blanket restrictions on word forms.

## Preserve Technical Meaning

Keep API names, enum values, commands, paths, code examples, and citations exact.
Retain distinctions between documented evidence, heuristic inference, and unknown evidence.
Keep normative Nepali transcripts and quoted source wording unchanged.
Review Nepali UI prose separately for clarity.

Apply the guide as documents change. Preserve historical release notes unless they need a factual correction.

## Review

Before accepting a documentation change:

1. Compare requirements, exceptions, and examples with the original text and implementation.
2. Check local links and commands.
3. Confirm that a reader can identify prerequisites, follow the steps, and recognize success.

Use human review during the pilot. Consider advisory automation only after recurring problems are clear.
