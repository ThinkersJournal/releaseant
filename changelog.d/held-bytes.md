kind: a held version says whether its bytes match
---
When the run stops on a held version, the stop and its ledger line now say whether the registry's `.crate` is byte-identical to the package of the commit. It still stops either way. New provided method `Registry::packaged_checksum`.
