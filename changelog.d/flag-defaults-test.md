kind: Tests
---
A test pins the two flag defaults the README states as numbers: `--reuse-verified-hours` 12 and `--retry-pause` 120. Changing either to 24 or 60 left every test green before; now it fails by name.
