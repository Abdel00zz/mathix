# Guide de conversion et rédaction des blocs `intro` (fiches de révision JSON)

Le type `"intro"` structure l’entrée dans un chapitre et dans chacune de ses sections. Il permet de séparer visuellement l’accroche pédagogique du contenu de cours proprement dit (définitions, propriétés, formules à trous `\blank{}` et applications).

Le moteur de rendu des fiches de révision (`public/data/<classe>/<chapitre>/revisions/*.json`) reconnaît **deux usages distincts** du type `"intro"` selon son emplacement dans le fichier JSON.

---

## 1. Les deux types d’`intro` dans une fiche

| Emplacement | Condition JSON | Rendu dans la fiche |
| --- | --- | --- |
| **1. Introduction générale du chapitre** (en haut de la fiche, avant la section `A.`) | Première section avec `"title": ""` contenant uniquement des blocs de type `"intro"` (ou `"history"`). | Zone ouverte sans cadre ni lettre de section (`.ls-intro-zone`), texte en police lisible, portrait de savant optionnel façon Polaroïd à droite, mise en valeur avec `\savant{}`, `\objectif{}` et `\defi{}`. |
| **2. Chapeau de section** (premier bloc d’une section titrée `A.`, `B.`, `C.`…) | Premier objet de `blocks` avec `"type": "intro"` et **sans** champ `media`. | Bandeau d’accroche serré, sans arrondi, à fort contraste (fond noir texte blanc en mode clair, adapté en mode sombre), qui résume l’objectif de la section en 1 à 2 phrases. |

> **Valeur canonique** : toujours écrire `"type": "intro"`. L’alias `"introduction"` est toléré pour la rétrocompatibilité, mais ne doit plus être utilisé dans les nouvelles conversions.

---

## 2. Repérer quoi convertir en `"intro"` (et quoi laisser en `"text"`)

Dans les fiches existantes, le premier paragraphe d’une section est souvent encore encodé en `"type": "text"`. Voici comment trancher rapidement bloc par bloc :

### Convertir en `"type": "intro"`

Convertir le bloc si **toutes** ces conditions sont réunies :

1. Il se situe en **première position** (`blocks[0]`) d’une section titrée (`A.`, `B.`, `C.`…).
2. Il joue un rôle d’**accroche ou de synthèse** (1 à 3 phrases courtes annonçant ce que la section rappelle, explique ou permet de faire).
3. Il ne contient **pas** de formule centrale de cours à compléter (`\blank{}`), ni de question socratique (`title` avec `\mathqst{}`), ni de liste d’étapes (`\begin{enumerate}`).
4. Il ne porte pas de champ `uid` de bloc de cours (ou bien c’est un simple paragraphe d’ouverture).

### Conserver en `"type": "text"`

Ne **pas** convertir le bloc s’il correspond à l’un de ces cas :

- C’est le **deuxième paragraphe** (ou un bloc suivant) contenant l’énoncé mathématique du cours, une définition, une propriété ou une formule.
- Il contient au moins un champ `\blank{...}` à révéler.
- Il possède un `title` pédagogique (ex. `"Comment définit-on \mathqst{...} ?"`).
- Il s’agit d’un bloc `cela_permet_de`, `application`, `example`, `warning`, `remark`, `method` ou `proof`.

### Tableau de décision rapide

| Caractéristique du bloc | Type cible |
| --- | --- |
| Paragraphe d’ouverture historique/technologique en tout début de fiche (section sans `title`) | `"intro"` |
| 1er paragraphe court d’une section annonçant le thème de la section | `"intro"` |
| 2e paragraphe contenant la définition, le théorème ou les formules `$$...$$` | `"text"` (ne pas convertir) |
| Bloc contenant `\blank{...}` ou `title` avec `\mathqst{...}` | `"text"` (ne pas convertir) |
| Liste d’objectifs (« Cela permet de : ») | `"cela_permet_de"` (ne pas convertir) |

---

## 3. Modèles Avant / Après pour convertir une fiche JSON

### Cas A — Convertir le premier paragraphe d’une section (`"text"` → `"intro"`)

**Avant :**

```json
{
  "id": "integ-express-definition",
  "category": "course",
  "title": "Comment définir et calculer une intégrale ?",
  "blocks": [
    {
      "type": "text",
      "content": "L'intégrale de $a$ à $b$ se calcule à l'aide d'une primitive. Cette section rappelle sa définition, puis le lien entre intégrale et primitive."
    },
    {
      "type": "text",
      "uid": "integ-express-outil-01",
      "title": "Comment définit-on \\mathqst{l'intégrale} de $a$ à $b$ d'une fonction ?",
      "content": "Soit $f$ une fonction \\blank{continue} sur un intervalle $I$..."
    }
  ]
}
```

**Après :**

```json
{
  "id": "integ-express-definition",
  "category": "course",
  "title": "Comment définir et calculer une intégrale ?",
  "blocks": [
    {
      "type": "intro",
      "content": "L'intégrale de $a$ à $b$ se calcule à l'aide d'une primitive. Cette section rappelle sa définition, puis le lien entre intégrale et primitive."
    },
    {
      "type": "text",
      "uid": "integ-express-outil-01",
      "title": "Comment définit-on \\mathqst{l'intégrale} de $a$ à $b$ d'une fonction ?",
      "content": "Soit $f$ une fonction \\blank{continue} sur un intervalle $I$..."
    }
  ]
}
```

Seul le premier bloc passe de `"text"` à `"intro"`. Le deuxième bloc (le cours) reste en `"text"`, ce qui préserve sa lecture fluide sans encadré noir.

---

### Cas B — Ajouter une introduction générale historique et technologique (en haut de la fiche)

Insérer cette section en **tout premier élément** (`sections[0]`) du tableau `sections`, avec `"title": ""` :

```json
{
  "id": "<slug-chapitre>-intro",
  "category": "course",
  "title": "",
  "blocks": [
    {
      "type": "intro",
      "content": "Né des travaux d'Archimède sur les aires courbes, puis unifié au $\\mathrm{XVII}^{\\mathrm{e}}$ siècle par \\savant{Gottfried Wilhelm Leibniz} — qui inventa le signe $\\displaystyle\\int$ issu du « S » de \\textit{summa} — et par Isaac Newton, le calcul intégral permet d'\\objectif{additionner une infinité de variations infinitésimales pour calculer exactement une aire, un volume ou une grandeur cumulée}. Aujourd'hui, cette idée irrigue nos technologies quotidiennes : GPS, imagerie médicale (IRM), moteurs 3D et modélisation en intelligence artificielle. La \\defi{difficulté} consiste à relier rapidement l'expression à intégrer à une primitive adaptée ou à une intégration par parties.",
      "media": {
        "src": "https://upload.wikimedia.org/wikipedia/commons/6/6a/Gottfried_Wilhelm_von_Leibniz.jpg",
        "type": "image",
        "position": "float-right",
        "width": "15%",
        "caption": "Gottfried Wilhelm Leibniz (1646–1716)"
      }
    }
  ]
}
```

#### Structure rédactionnelle recommandée (4 à 6 lignes)

1. **Origine historique** : contexte et savant marquant mis en valeur avec `\savant{Nom Prénom}`.
2. **Idée clé / intuition** : phrase centrale surlignée avec `\objectif{...}`.
3. **Applications technologiques modernes** : 3 à 5 usages concrets (GPS, cryptographie, IRM, 3D, IA, finance, acoustique…).
4. **Point de vigilance du chapitre** : courte phrase d’orientation avec `\defi{difficulté}` (ou `\defi{clé}`).

---

## 4. Référence des champs et macros éditoriales

### Champs du bloc `intro`

| Champ | Obligatoire | Détails |
| --- | --- | --- |
| `type` | Oui | Toujours `"intro"`. |
| `content` | Oui | Chaîne de texte (avec LaTeX échappé en JSON : `\\`). |
| `media` | Non (uniquement pour l’intro d’ouverture) | Objet image du savant. **Ne pas ajouter** sur un chapeau de section si l’on souhaite le bandeau noir. |

### Sous-champs recommandés pour `media` (portrait de savant)

| Champ | Valeur recommandée | Rôle |
| --- | --- | --- |
| `src` | Chemin local `/images/...` ou URL fiable (ex. Wikimedia Commons) | Source de l’image du portrait. |
| `type` | `"image"` | Type de média. |
| `position` | `"float-right"` | Place le tirage Polaroïd à droite sur ordinateur/tablette et centré en compact sur mobile. |
| `width` | `"15%"` | Largeur proportionnée sur grand écran (automatiquement plafonnée sur mobile). |
| `caption` | `"Prénom Nom (naissance–décès)"` | Légende manuscrite sous le portrait. |

### Macros éditoriales disponibles dans `content`

| Macro | Rendu | Usage conseillé |
| --- | --- | --- |
| `\\savant{...}` | Mise en avant colorée du nom du mathématicien | Une fois dans l’intro générale d’ouverture. |
| `\\objectif{...}` | Surlignage fluo éditorial de l’idée maîtresse | Une phrase courte (1 à 2 lignes max) dans l’intro d’ouverture. |
| `\\defi{...}` | Mise en gras sobre du mot-clé de vigilance | Introduire le point délicat du chapitre. |
| `\\textit{...}` | Italique éditorial | Terme latin, étymologie ou titre d’ouvrage. |
| `$\\displaystyle ...$` | Formule mathématique en taille display | Obligatoire pour tout `\\int`, `\\sum`, `\\lim` ou `\\prod` inline. |

---

## 5. Pièges à éviter et vérification

- **Ne pas mettre de `title` sur la section d’ouverture** : si `"title"` n’est pas vide (`""`), la section sera numérotée `A.`, enfermée dans une feuille quadrillée et ajoutée au sommaire.
- **Ne pas convertir les blocs contenant `\blank{}`** : un bloc `"intro"` est un repère de lecture, jamais un exercice à trous.
- **Échapper les antislashs en JSON** : toute commande LaTeX s’écrit avec un double antislash (`\\savant{...}`, `\\displaystyle\\int`, `\\dfrac{1}{2}`).
- **Cohérence avec le lexique** : les mots du lexique de la fiche sont automatiquement rendus cliquables (FR → AR) aussi bien dans l’intro d’ouverture que dans les chapeaux de section.
- **Validation obligatoire après édition** :
  1. Lancer `node scripts/audit.mjs` à la racine du projet et vérifier `0` JSON invalide et `0` erreur KaTeX.
  2. Si la fiche modifiée possède déjà une surcharge publiée dans la base en ligne (`overrides`), penser à la republier depuis le Studio ou à la synchroniser afin que la version en ligne reflète les changements.
