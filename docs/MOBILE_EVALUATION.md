# Offline Mobile Evaluation

iOS and Android evaluation ZIPs in the v0.1.5 release set share the Python and CLI releases' source commit.
Before evaluating a package:

1. Compare `source_commit` across the packages' `manifest.json` files.
2. Compare `fixtures.sha256` and `origin_fixtures.sha256` across those manifests.
3. Verify each payload file against its SHA-256 checksum in the manifest.

The compared fields must match across this release set.
The manifest provides checksums. It is not a signature.

The dictionary and rules are compiled into each native library.
Checking text requires no server, network connection, API key, or downloaded lexicon.
During integration, resolve build dependencies such as Kotlin/JNA.
The checker does not fetch them at runtime.

## iOS

The ZIP contains `VarnavinyasBindingsUniFFI.xcframework` with arm64 device and
arm64/x86_64 simulator libraries, their C headers and module maps.
It also contains `bindings/varnavinyas_bindings_uniffi.swift`.
The minimum deployment target is iOS 13.
Use the generated bindings and native library from the same ZIP.
Do not embed the static XCFramework as a dynamic framework.

1. Add the static XCFramework to the Xcode target.
2. Compile `bindings/varnavinyas_bindings_uniffi.swift` and `evaluation/evaluate.swift` in the same application module.

For integrations that configure search paths directly, `bindings/` also contains the generated C header and module map.

Example checker call:

```swift
let json = checkTextWithAllOptions(text: "संघीय", grammar: false,
    punctuationMode: .strict, orthographyMode: .commonEditorial,
    includeNoopHeuristics: false)
```

## Android

The package contains arm64-v8a, armeabi-v7a, and x86_64 libraries built for API 21 or later.
Use Kotlin 1.9 or later.
Use the generated bindings and native libraries from the same ZIP.

1. Copy `jniLibs/` into the Android module's `src/main/jniLibs/`.
2. Copy the generated `bindings/uniffi/` sources into the module's Kotlin source set.
3. Add this dependency to the module:

   ```kotlin
   implementation("net.java.dev.jna:jna:5.13.0@aar")
   ```

The namespace is `uniffi.varnavinyas_bindings_uniffi`. The library loads through JNA.
If R8/ProGuard is enabled, keep the generated binding classes and JNA classes.
For example:

```text
-keep class uniffi.** { *; }
-keep class com.sun.jna.** { *; }
```

Example checker call:

```kotlin
val json = checkTextWithAllOptions("संघीय", false, PunctuationMode.STRICT,
    OrthographyMode.COMMON_EDITORIAL, false)
```

## API and Diagnostic Contract

`checkText` and the older `checkTextWithOptions` keep Academy-strict orthography.
`checkTextWithAllOptions` adds explicit orthography selection.
Both platforms return JSON diagnostic strings with the same fields and meanings.

### Orthography and Diagnostic Kinds

| Mode | Reviewed common form such as `संघीय` | Ordinary mistake such as `हामि` |
| --- | --- | --- |
| `academy-strict` | `Error`; correction is `सङ्घीय` | `Error`; correction is `हामी` |
| `common-editorial` | `Variant`; correction is `सङ्घीय` | `Error`; correction is `हामी` |

For these spelling diagnostics, `correction` contains the Academy spelling in either mode.
Display a reviewed `Variant` as an optional form. Exclude it from bulk correction.

Starting with v0.1.3, selected converb context suggestions are available independently of `grammar`.
For example, `पत्रहरूलाई लेखि पठाइन्` offers `लेखी` as an `Ambiguous` reading in both orthography modes.
For an `Ambiguous` diagnostic:

1. Display the conditional explanation.
2. Require an individual choice.
3. Exclude it from bulk correction.

Inflected following verbs are supported only for reviewed families.
Genitives such as `पत्रको` do not establish the writing-object reading.

### Spans, Identifiers, and Options

- `span_start` and `span_end` are zero-based **UTF-8 byte offsets** in the original text.
  The end offset is excluded. Convert byte offsets before indexing Swift strings or Kotlin UTF-16 text.
- `rule_code` and `category_code` are stable identifiers.
  Display labels and the number of alternate reasons can change.
  Empty `alternate_reasons` is omitted. Ignore unfamiliar fields for forward compatibility.
- `grammar` enables heuristic diagnostics and is off by default.
  In evaluation and production, set this option explicitly.

### Origin Provenance

`classify` preserves its four-way compatibility enum. Its fallback Deshaj does not prove origin.
To present origin evidence, use `classifyWithProvenance`:

```swift
let decision = classifyWithProvenance(word: "नेपाले")
assert(decision.origin == nil && decision.source == .unknown)
```

```kotlin
val decision = classifyWithProvenance("नेपाले")
check(decision.origin == null && decision.source == OriginSource.UNKNOWN)
```

The `OriginDecision` record has three fields:

| Field | Meaning |
| --- | --- |
| `origin` | Optional origin category; `nil`/`null` when evidence is unknown |
| `source` | `Override` or `Kosha` for documented evidence; `Heuristic` for inference; `Unknown` for no evidence |
| `confidence` | Evidence score; zero when evidence is unknown |

Only `origin` is nullable. Scores are not calibrated probabilities.
A documented Deshaj result remains distinct from unknown origin.
Existing `Origin` enum cases and `classify` behavior are unchanged.
Compile the generated bindings with the matching native library.

## Shared Fixtures and Evaluation

Both ZIPs contain the identical `fixtures/diagnostics.json`, including options
and full expected diagnostics. Cases cover both modes, clean and incorrect
pronouns, ambiguous verbs, multiline UTF-8 offsets, alternate reasons, grammar,
and punctuation.

When comparing fixture results:

- Preserve array order.
- Ignore JSON object-key order.
- If your client reserializes numeric confidence, compare it with a small floating-point tolerance.

`evaluation/evaluate.swift` and `evaluation/Evaluate.kt` run these fixtures
through the generated bindings, followed by the eight origin cases in
`fixtures/origins.json`.

For command-line evaluation:

1. Compile the harness with the generated bindings and matching native library.
2. Supply `fixtures/diagnostics.json` as the first argument.
3. Supply `fixtures/origins.json` as the second argument.
4. Confirm that all diagnostic and origin comparisons pass.

Kotlin's harness uses `org.json`. Android provides it; host JVM evaluation requires it as a separate dependency.
The repository harness compares JSON recursively.
It does not use `JSONArray.similar()`, which Android's platform API lacks.

For an app test target, adapt the harness to read bundled fixture resources.
The v0.1.2 ZIP contains the earlier JVM-only comparison.
If adapting that package for Android, use the current repository's `release/Evaluate.kt`.

Release workflows execute the fixtures through generated Swift/Kotlin bindings
against the host native library. iOS additionally type-checks the generated
Swift for the simulator SDK. These checks verify that bindings produce the expected JSON.
Test device-specific library loading, text indexing, and UI behavior in your application.
Both archives contain evaluation packages, not App Store or Play Store apps.

### Refreshing Fixtures

The diagnostic fixture source is `docs/tests/mobile_diagnostics.json`.
To accept an intended behavior change:

1. Export the fixtures:

   ```bash
   cargo run -p varnavinyas-bindings-uniffi --example export_evaluation_fixtures
   ```

2. Review the JSON diff.
3. Run the integration test:

   ```bash
   cargo test -p varnavinyas-bindings-uniffi --test evaluation_fixtures
   ```

Keep expected results fixed during release builds. Do not regenerate them silently.
