# Guide du lexique interactif

Le lexique sert à lever une difficulté de vocabulaire pendant la lecture. Un mot du lexique est souligné d'un pointillé gris ; le toucher ouvre sa définition en français et en arabe.

Un mot n'est cliquable que là où l'auteur l'a marqué, avec `\terme{clé}{texte affiché}`. L'application ne cherche plus les mots toute seule : on choisit l'endroit, donc le sens est toujours le bon.

Les mots de consigne (« Montrer que », « En déduire ») ne vont pas dans le lexique. Ils se marquent avec `\mot{clé}{texte}` et leur traduction est commune à toutes les fiches, dans `public/data/consignes.json`.

## Choisir les bons mots

Ajouter un terme seulement s’il aide l’élève à comprendre une idée, une étape du raisonnement ou une consigne présente dans la fiche. Le mot doit être réellement employé dans cette fiche et sa traduction doit conserver son sens mathématique.

Avant de l’ajouter, vérifier ces trois points :

1. L’élève peut-il buter sur ce terme pour comprendre le passage ?
2. La traduction arabe aide-t-elle à saisir l’idée ou l’intuition, au-delà d’une simple répétition du mot français ?
3. Le terme a-t-il bien ce sens-là, à l’endroit où il est marqué ?

Éviter les mots de liaison, le vocabulaire courant, les lettres et symboles de formule, les mots absents de la fiche et les termes techniques qui n’aident pas à comprendre le cours. Ne pas traduire tous les mots : une sélection courte et utile rend les termes interactifs faciles à reconnaître.

Choisir une expression entière quand le sens dépend de plusieurs mots. Séparer les notions proches lorsque leur traduction ou leur rôle diffère. Par exemple, **dérivation** désigne l’opération — **الاشتقاق** — tandis que **dérivée** désigne la fonction obtenue — **المشتقة**. Le texte autour du terme et la définition du lexique doivent aider l’élève à faire ce lien.

Pour un pluriel ou un accord, garder la même clé et changer le texte affiché : `\terme{derivee}{dérivées}`. Si un mot change de sens selon le contexte, créer deux entrées, avec deux clés.

### Vocabulaire retenu pour la fiche « Mise à niveau »

Ces entrées sont liées aux cinq parties de cette fiche. Elles privilégient les notions nécessaires pour suivre l’analyse, les suites et la trigonométrie.

| Terme | Arabe | Pourquoi il aide |
| --- | --- | --- |
| Limite | نهاية | Nomme la valeur étudiée quand la variable se rapproche d’un point ou de l’infini. |
| Limite à gauche | النهاية اليسرى | Distingue l’approche par des valeurs inférieures. |
| Limite à droite | النهاية اليمنى | Distingue l’approche par des valeurs supérieures. |
| Forme indéterminée | شكل غير محدد | Explique pourquoi une première substitution ne suffit pas. |
| Dérivation | الاشتقاق | Désigne l’opération qui conduit à la dérivée. |
| Dérivée | المشتقة | Désigne la fonction utilisée pour étudier pente et variations. |
| Tangente | مماس | Relie la pente calculée à la droite qui suit localement la courbe. |
| Sens de variation | منحى التغير | Aide à lire où la fonction augmente ou diminue. |
| Extremum | قيمة حدية | Nomme une valeur extrême sans confondre maximum et minimum. |
| Maximum local | قيمة عظمى محلية | Garde le sens « maximum » quand il apparaît dans une phrase. |
| Minimum local | قيمة صغرى محلية | Garde le sens « minimum » quand il apparaît dans une phrase. |
| Asymptote | مقارب | Relie le comportement à l’infini ou près d’une valeur exclue à une droite. |
| Suite numérique | متتالية عددية | Identifie une liste de termes indexés. |
| Suite arithmétique | متتالية حسابية | Fait retenir l’ajout répété d’une même raison. |
| Suite géométrique | متتالية هندسية | Fait retenir la multiplication répétée par une même raison. |
| Relation de récurrence | علاقة رجعية | Explique comment un terme est calculé à partir du précédent. |
| Sinus | الجيب | Donne le repère trigonométrique vertical sur le cercle. |
| Cosinus | جيب التمام | Donne le repère trigonométrique horizontal sur le cercle. |
| Fonction tangente | دالة الظل | Rappelle le rapport sinus/cosinus utilisé dans la fiche. |

## Déclarer le lexique dans la fiche

Le lexique est à la racine de la fiche, au même niveau que `header`, `accueil` et `sections` :

```json
{
  "lexique": [
    {
      "key": "derivee",
      "term": "Dérivée",
      "arabic": "المشتقة",
      "definition": "La fonction $f'$ qui donne, en chaque point, la pente de la tangente.",
      "definitionAr": "الدالة $f'$ التي تعطي ميل المماس في كل نقطة."
    }
  ]
}
```

Puis, dans un texte de la fiche :

```json
"Le signe de la \\terme{derivee}{dérivée} donne le sens de variation."
```

| Champ | Règle |
|---|---|
| `key` | courte, sans accent ni espace, unique dans la fiche : c'est elle que cite `\terme` |
| `term` | le terme français, avec sa majuscule |
| `arabic` | le terme du manuel marocain |
| `definition` | une phrase simple : le sens dans ce chapitre |
| `definitionAr` | la même phrase en arabe |

### Règles

- Marquer un terme **une fois par paragraphe**, là où il aide, pas à chaque apparition.
- Ne pas marquer un mot dans un titre, dans une formule ni dans la réponse d'un trou.
- Partir du dictionnaire de [GUIDE_REVISION_EXPRESS.md](GUIDE_REVISION_EXPRESS.md), annexe B.
- Une entrée que rien ne cite ne sert à rien : l'employer ou la retirer.

`node scripts/check-revision.mjs <fiche.json>` refuse un `\terme` dont la clé n'existe pas.
