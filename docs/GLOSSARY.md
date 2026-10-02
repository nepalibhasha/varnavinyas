# Documentation Glossary

Use these meanings in English project documentation. API names and serialized values remain unchanged.

| Term | Meaning in this project |
| --- | --- |
| Artifact | A built package distributed to client applications, such as a browser ZIP, Python wheel, or mobile evaluation ZIP. |
| Binding | An interface that exposes the Rust library to another language. Generated bindings must match the native library they call. |
| Client application | An application that uses the checker or analysis APIs. Use this instead of “downstream consumer” when the application is the subject. |
| Diagnostic | A checker result with a kind, explanation, and location. Some diagnostics suggest a correction; others require review or provide information. |
| `Error` | A diagnostic that the client treats as blocking. Its correction identifies the prescribed replacement. |
| `Variant` | A diagnostic for an optional form or informational analysis. It is non-blocking unless the user explicitly chooses to fail checks on suggestions. Follow the rule-specific contract before applying its `correction`. |
| `Ambiguous` | A diagnostic for a conditional reading that requires individual review. A nonempty correction does not establish an error. |
| Orthography mode | The selected spelling policy. `academy-strict` is the default; `common-editorial` makes curated common spellings optional variants. |
| Correction target | A spelling eligible for use as a suggested output under the reviewed lexicon policy. Mere lexicon membership is insufficient. |
| Attested form | A form found in the lexical or source evidence. Attestation alone does not establish prescribed spelling, origin, or word structure. |
| Origin | A word's classification as Tatsam, Tadbhav, Deshaj, or Aagantuk. Use origin provenance to distinguish evidence from a compatibility fallback. |
| Provenance | Information about the source of a result. For origin, this distinguishes reviewed overrides, dictionary metadata, heuristics, and unknown evidence. |
| Heuristic | An inference from a pattern or context. Label it as inferred and preserve its documented limits. |
| Unknown origin | No supported origin evidence. Python, Swift, Kotlin, and CLI provenance results use an absent origin; browser word analysis uses the string `"unknown"`. Rust callers use `supported_origin()` to omit the legacy fallback. |
| Confidence | A result score. Origin evidence scores and compound ranking scores are not calibrated probabilities. |
| Fixture | A stored test input and expected output, with checker options where applicable. Shared fixtures let bindings compare results against the same expectations. |
| Corpus snapshot | Stored checker output for a fixed text corpus. Review changes before accepting a new snapshot. |
| UTF-8 byte span | A range measured in UTF-8 bytes. Diagnostic spans start at zero and exclude the end offset. Convert them before using UTF-16 indices. |
| Lemma | The dictionary form associated with an analyzed word or verb component. A linking form such as `खोजि` is not its lemma `खोज्नु`. |
| Surface form | The spelling present in the input. For APIs or UIs, use “interface”, “binding”, or the component's name instead of “surface”. |

For diagnostic and API details, see [integration notes](INTEGRATION_NOTES.md) and the [CLI JSON contract](CLI_JSON_CONTRACT.md).
CLI locations use one-based lines and character columns; the CLI converts native byte spans before reporting them.
