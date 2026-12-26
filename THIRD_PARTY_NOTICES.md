# Third-party software notices

AURIX integrates the following upstream projects as pinned Git submodules or release sources. Their original copyright and license files are kept in the corresponding source trees.

| Component | Upstream project | License | AURIX role |
|---|---|---|---|
| Hexface | https://github.com/NullMagic2/Hexface | LGPL-2.0-or-later for the desktop; the Thunar component is GPL-2.0-or-later | AURIX Desktop session and applications |
| Umbra Code Editor | https://github.com/NullMagic2/Umbra | MIT | AURIX Studio |
| HexTk | https://github.com/NullMagic2/HexTk | LGPL-2.0-or-later | Shared native UI toolkit |

The Linux Umbra executable statically links HexTk. Distribution of that executable must continue to comply with HexTk's LGPL terms, including applicable relinking and corresponding-source requirements. See the upstream [Umbra architecture and relinking notes](https://github.com/NullMagic2/Umbra/blob/main/ARCHITECTURE.md#linux-build-and-relinking) and the HexTk license.

AURIX changes product-facing desktop entries and selected UI labels only. Upstream source identities, copyright notices, internal configuration directories, and license files are retained.
