# Samsung One UI 9 Design Guideline (Extracted from SM-S928B / Android 17)

Real design tokens extracted directly via ADB + `aapt2` (no root) from `SecSettings.apk` on **Galaxy S24 Ultra (`SM-S928B`, Android 17, One UI `90000`)**.

## 1. Layout & UX Principles
- **Viewing vs. Interaction Area:** Upper ~35–40% of the screen holds the collapsible extended title (`34sp`); controls, lists, and primary actions sit in the lower reachable zone.
- **Surface-based Hierarchy (No Heavy Borders):** Separate sections by surface contrast instead of visible 1px borders. Use `1px–3px` hairlines only for internal list dividers.
- **Large Rounded Containers:** All grouped cards and bottom sheets use **`26dp`** corner radius (`sesl_rounded_corner_radius`).

## 2. Color Tokens

### Dark Mode
| Role | Token | Hex |
|---|---|---|
| Screen Canvas / Outer Bg | `sesl_round_and_bgcolor_dark` | `#010102` |
| Card / Section Surface | `sesl_background_color_dark` | `#17171A` |
| Floating / Elevated Surface | `sesl_background_floating_dark` | `#252528` |
| Secondary Button Fill | `sesl_btn_background_color_dark` | `#3A3A3D` |
| Primary Text | `sesl_primary_text_color_dark` | `#FCFCFF` |
| Secondary Text | `sesl_secondary_text_color_dark` | `#A3A3A7` |
| Hint / Unfocused Input | `sesl_edit_text_hint_color_dark` | `#999999` |
| Primary Brand Accent | `sesl_primary_color_dark` | `#387AFF` |
| Success / Functional Green | `sesl_functional_green_text_dark` | `#58DB9C` |

### Light Mode
| Role | Token | Hex |
|---|---|---|
| Screen Canvas / Outer Bg | `sesl_round_and_bgcolor_light` | `#F3F3F5` |
| Card / Section Surface | `sesl_background_color_light` | `#FCFCFF` |
| Floating / Elevated Surface | `sesl_background_floating_light` | `#FAFAFF` |
| Secondary Button Fill | `sesl_btn_background_color_light` | `#E4E4E7` |
| Primary Text | `sesl_primary_text_color_light` | `#010102` |
| Secondary Text | `sesl_secondary_text_color_light` | `#848487` |
| Hint / Unfocused Input | `sesl_edit_text_hint_color_light` | `#8C8C91` |
| Primary Brand Accent | `sesl_primary_color_light` | `#387AFF` |

## 3. Spacing, Radius & Dimensions
- **Card / Section Corner Radius:** `26dp` (`sesl_rounded_corner_radius`)
- **Action Bar Height:** `56dp` (`60dp` on tall screens `h442dp+`)
- **List Item Horizontal Padding:** `12dp` (`18dp` on `w251dp+`)
- **Dialog Padding:** `24dp` (`sesl_dialog_padding`)
- **Search Bar Preferred Height:** `64dp` (bottom bar: `72dp`)
- **Switch Width:** `32dp` (`sesl_switch_width`)

## 4. Typography Scale
- **Extended AppBar Title:** `34sp` (`30sp` with subtitle)
- **Headline:** `24sp`
- **Title:** `20sp`
- **Medium / Large:** `18sp` / `17sp`
- **Menu:** `16sp`
- **Body (`body_1`):** `14sp`
