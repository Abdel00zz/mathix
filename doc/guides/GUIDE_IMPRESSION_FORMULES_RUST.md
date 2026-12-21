# Guide — Sélection d’exercices à l’impression & Formules mathématiques (JS/CSS + Rust/WASM)

Ce guide résume les correctifs **actifs immédiatement dans le navigateur** (JS + CSS) ainsi que le code **Rust/WASM** déjà mis à jour et prêt à être compilé sur une machine disposant de la chaîne Rust (`cargo` / `wasm32-unknown-unknown`).

---

## 1. Ce qui fonctionne déjà en direct (sans recompiler Rust)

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

## 2. Modifications déjà intégrées dans le moteur Rust

- **`engines/rust/mathix_frontend/src/views/print.rs`** :
  - Ajout de `pub exercise_range: String` dans `PrintStudioState` et gestion de `"exerciseRange"` dans `apply_option`.
  - Ajout de `parse_exercise_range(&str, &[u64]) -> ExerciseRangeParse` (même grammaire que `assets/js/print-range.js` : virgules, points-virgules, espaces, tirets `-`/`–`/`—`, plages inversées, déduplication, détection des jetons invalides et numéros hors série).
  - Filtrage natif des exercices dans `render_print_surface` (incluant le recalcul du `Barème` et des sauts de page) et rendu natif du champ `data-opt="exerciseRange"` dans `render_print_modal_html`.
  - Test unitaire Rust `parses_and_filters_exercise_ranges_cleanly` ajouté dans `views::print::tests`.
- **`engines/rust/mathix_frontend/src/student.rs`** :
  - Lecture de `value` pour `Action::PrintOpt` lorsque `opt == "exerciseRange"`, et réinitialisation de `exercise_range` à l’ouverture / fermeture de la modale d’impression (`ExoPrint`, `PrintClose`, `PrintClosed`).
- **`assets/js/wasm-host.js`** :
  - Préservation du focus et de la position du curseur dans `input[data-opt="exerciseRange"]` lors des rafraîchissements du dialogue par WASM.

---

## 3. Commandes pour compiler et synchroniser Rust/WASM en local

Prérequis sur votre poste : Rust (`rustup target add wasm32-unknown-unknown`) et `node >= 20`.

```bash
# 1. Exécuter les tests unitaires Rust (incluant print::tests::parses_and_filters_exercise_ranges_cleanly)
npm run test:rust

# 2. Recompiler les moteurs WASM (élève + admin)
cargo build --release --manifest-path engines/rust/Cargo.toml \
  -p mathix_frontend --target wasm32-unknown-unknown
cp engines/rust/target/wasm32-unknown-unknown/release/mathix_frontend.wasm engines/mathix_app.wasm

cargo build --release --manifest-path engines/rust/Cargo.toml \
  -p mathix_frontend --features admin --target wasm32-unknown-unknown
cp engines/rust/target/wasm32-unknown-unknown/release/mathix_frontend.wasm engines/mathix_admin.wasm

# (Si votre dépôt principal contient scripts/build-rust.mjs, vous pouvez aussi exécuter :)
# npm run build:rust

# 3. Lancer la suite de tests Node (sélection d'exercices, formules, révision express, hors-ligne)
npm test
```

> Pensez ensuite à mettre à jour le paramètre `?v=` de `mathix_app.wasm` / `mathix_admin.wasm` dans `index.html`, `admin/index.html` et `sw.js`. Une fois les binaires WASM recompilés, le champ `data-opt="exerciseRange"` est servi nativement par Rust et le repli JS de `wasm-host.js` s’efface automatiquement sans doublon.
