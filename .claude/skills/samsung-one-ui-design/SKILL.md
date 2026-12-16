---
name: samsung-one-ui-design
description: >
  Samsung One UI 9 (Android 17) design system, visual anatomy, color tokens,
  widget specs, typography, and motion guidelines extracted from a real Galaxy
  S24 Ultra (SM-S928B). Use whenever designing, styling, or building UI
  components, screens, or prototypes that should follow Samsung One UI.
---

# Samsung One UI 9 Design System

Follow the extracted Samsung One UI 9 specification and reference assets in this project whenever designing or styling interfaces in One UI style.

## Reference Assets in This Repo
- **Full Design & Widget Specification:** `docs/samsung_one_ui_9_guideline.md`
- **Official Fonts:** `docs/one_ui_9_reference/fonts/OneUISans-VF.ttf`, `SECNum-VF.ttf`, `SECNumFixed-VF.ttf`
- **Motion & Animators:** `docs/one_ui_9_reference/animations/sesl_animations.txt`
- **Live Screen & Layout Hierarchy:** `docs/one_ui_9_reference/current_screen.png` and `docs/one_ui_9_reference/ui_dump.xml`

## Core Rules to Apply
1. **Viewing vs. Interaction Zone:** Reserve the upper ~35–40% for the collapsible extended title (`34sp`, collapses to `56dp` inline toolbar); keep interactive controls and primary actions in the lower reachable zone.
2. **Surface Contrast, Not Borders:** Separate grouped `26dp`-rounded cards (`#17171A` dark / `#FCFCFF` light) from the canvas (`#010102` dark / `#F3F3F5` light) by surface tone without outer strokes.
3. **One UI Widgets:**
   - **Buttons:** Flat pills (`20dp–26dp` radius), no border, `#387AFF` primary CTA, `#3A3A3D` (dark) / `#E4E4E7` (light) secondary.
   - **Inputs:** Minimalist underline (`#999999`/`#8C8C91` unfocused, `#387AFF` focused) for forms; `64dp` pill containers for search bars.
   - **Dialogs & Sheets:** Anchor toward the lower third on mobile with `26dp` radius and `24dp` padding.
   - **Motion:** Decelerated transitions (`250–350ms`), `0.8 → 1.0` scale on popups without bouncy overshoot.
