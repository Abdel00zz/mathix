# Guide — Sélection d’exercices à l’impression & Formules mathématiques (JS/CSS + Rust/WASM)

Ce guide explique, pour qui modifie le code, comment fonctionnent l'impression d'une partie des exercices et l'ajustement des grandes formules, dans le navigateur (JS + CSS) et dans le moteur Rust.

---

## 1. Dans le navigateur (JS + CSS)

### Sélection d’exercices par plage texte (`1, 3, 5-7`)
- **`assets/js/print-range.js`** : parseur pur `parseExerciseRange(raw, availableNums)`, formatage du barème français `formatPointsFr`, et calcul d’échelle des formules `computeFormulaFitRatio`.
- **`assets/js/wasm-host.js`** (`enhancePrintDialog`, `applyPrintRangeFilter`) :
  - Injecte automatiquement le champ **Exercices à imprimer** (`ex. 1, 3, 5-7`) sous *Portée* dès que l’utilisateur choisit *Toute la série* / *Toute l’épreuve* (multi-exercices).
  - Filtre en temps réel l’aperçu A4 (`.st-pv-page`) et le document imprimé (`#prof-studio-print-job`), recalcule le total **Barème**, les sauts de page (`data-page-break`) et le résumé de pied de modale.
  - Désactive automatiquement l’injection JS dès qu’un binaire WASM compilé fournit nativement `input[data-opt="exerciseRange"]` (zéro doublon).
- **Tests unitaires Node** : `tests/print_range.test.mjs` (`npm test`).

### Formules mathématiques larges et hautes (écran & impression A4)
- **`assets/css/math.css`**, **`assets/css/lesson.css`**, **`assets/css/quiz.css`**, **`assets/css/studio.css`** :
  - Suppression du piège CSS `overflow-x: auto; overflow-y: visible` (qui forçait `overflow-y: auto` et faisait apparaître une barre de défilement verticale sur les formules hautes : fractions imbriquées, matrices, systèmes, sommes avec bornes).
  - Par défaut, `.katex-display` utilise `overflow: visible` avec un dégagement vertical généreux (`padding-block: 0.34em`) et masque toute barre de défilement (`scrollbar-width: none`, `::-webkit-scrollbar { display: none }`).
  - Seules les formules extrêmes dépassant encore après réduction automatique sur petit écran reçoivent la classe `.is-math-overflow` (défilement tactile horizontal sans barre visible ni défilement vertical).
  - En impression (`@media print` et `.print-surface`), `overflow: visible !important` et le multiplicateur `.print-surface .math-display-fitted > .katex-display > .katex` garantissent un ajustement propre en 1 ou 2 colonnes.
- **`assets/js/wasm-host.js`** (`fitDisplayMath`, `layoutPrintPreview`, `print-document`, `beforeprint`) :
  - Mesure hors écran de `#prof-studio-print-job` via `.prof-studio-print-job.is-measuring` (largeur utile A4 `180mm`) avant `window.print()`, car `display: none` empêchait toute mise à l’échelle des formules larges à l’impression réelle.
  - Échelle minimale adaptée au contexte : `0.55` à l’écran, `0.48` en impression 1 colonne, `0.44` en impression 2 colonnes.

---

## 2. Dans le moteur Rust

- **`engines/rust/mathix_frontend/src/views/`** : l'état dans `print_state.rs`, la fenêtre de réglage dans `print_dialog.rs`, la page imprimée dans `print.rs`.
  - Ajout de `pub exercise_range: String` dans `PrintStudioState` et gestion de `"exerciseRange"` dans `apply_option`.
  - Ajout de `parse_exercise_range(&str, &[u64]) -> ExerciseRangeParse` (même grammaire que `assets/js/print-range.js` : virgules, points-virgules, espaces, tirets `-`/`–`/`—`, plages inversées, déduplication, détection des jetons invalides et numéros hors série).
  - Filtrage natif des exercices dans `render_print_surface` (incluant le recalcul du `Barème` et des sauts de page) et rendu natif du champ `data-opt="exerciseRange"` dans `render_print_modal_html`.
  - Test unitaire Rust `parses_and_filters_exercise_ranges_cleanly` ajouté dans `views::print::tests`.
- **`engines/rust/mathix_frontend/src/student.rs`** :
  - Lecture de `value` pour `Action::PrintOpt` lorsque `opt == "exerciseRange"`, et réinitialisation de `exercise_range` à l’ouverture / fermeture de la modale d’impression (`ExoPrint`, `PrintClose`, `PrintClosed`).
- **`assets/js/wasm-host.js`** :
  - Préservation du focus et de la position du curseur dans `input[data-opt="exerciseRange"]` lors des rafraîchissements du dialogue par WASM.

---

## 3. Reconstruire après une modification

```bash
npm run test:rust
```

```bash
npm run build:rust && npm run build
```

```bash
npm test
```

`npm run build` met à jour lui-même les `?v=…` de `index.html`, `admin/index.html` et `sw.js`. Les moteurs livrés contiennent
déjà le champ `data-opt="exerciseRange"` : la version JavaScript de ce champ ne sert que de secours.
