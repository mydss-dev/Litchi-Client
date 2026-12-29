# Windows design contract

The old Flutter screen hierarchy is a feature checklist, not the visual template. This is a new consistent Windows presentation; follow the approved V1 brand and semantics without recreating existing layout faults.

- Desktop minimum viewport 900×700; test at 100%, 125%, 150%, with keyboard and resized windows. All main workspace edges align on an 8px spacing grid (4px only for small inline gaps).
- Shared field, select and button height 48px; field/button radius 16px; standard card radius 22px; status capsule 8px; icon control 12px. Main page padding 32px, section gap 24px, related fields 16px, label gap 8px. No page-specific odd dimensions.
- Use one typographic hierarchy: page 28/35, section 20/26, body 14/20, label 13/18, secondary 12/16. Native Segoe UI Variable first; support system text scale and truncation with full accessible titles.
- Opaque surfaces, restrained line borders; shadows only on floating layers. Use single brand semantic palette, contrast in both light and dark. Reserve success/error colors for truthful outcomes, not protocol decoration.
- Stable controls during load; only the active action disables, never the whole page. One connection lifecycle state, no duplicate indicators or fake status. A failed request keeps the last confirmed result, shows a real error, and supports retry. No generic placeholder fields for unimplemented functionality.
- Use real labels, visible keyboard focus, accessible name for icon controls; consistent alignment and component sizes. Add no explanation text repeating labels. P3 validates full native desktop UI, all responsive breaks and screenshot comparison.
