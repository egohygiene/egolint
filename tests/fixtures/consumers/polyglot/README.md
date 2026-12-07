# Polyglot consumer

The Rust manifest is stored as `Cargo.toml.fixture` and materialized by the integration tests and
smoke runner so Cargo includes the complete fixture in its archive.

This fixture has Rust, Python, JavaScript, YAML, JSON, Markdown and shell inputs. Its only EgoLint
configuration selects an embedded profile. Native validation proves source integrity; the full-image
smoke command separately exercises the fast engine selection. Neither result qualifies every bundled
tool.
