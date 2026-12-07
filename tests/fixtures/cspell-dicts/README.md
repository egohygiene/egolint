# CSpell dictionary fixtures

Owned, synthetic words exercise native CSpell10.0.1 trace behavior. `cover.trie`
was generated with that release's `cspell-trie-lib` `buildTrie`/`serializeTrie`
API from `triecovered`, with the optional executable reader header omitted because
this fixture is dictionary data. `cover.txt.gz` contains `gzipcovered` with deterministic
gzip metadata. No third-party vocabulary is copied into these small fixtures.

The raw Hunspell fixture deliberately distinguishes a plain word from an
affix-bearing entry: CSpell10.0.1 trace reads `plain`, but does not expand `craft/S`
through the neighboring `.aff`. Tests preserve that boundary. The installed
English dictionary exercises an actual compiled Hunspell-derived trie separately.
