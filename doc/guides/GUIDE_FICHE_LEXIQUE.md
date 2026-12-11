# Guide du lexique interactif

Le lexique sert à lever une difficulté de vocabulaire pendant la lecture. Dans une fiche qui contient des entrées `lexique`, les termes sélectionnés dans le texte sont cliquables : un clic affiche leur traduction arabe pendant cinq secondes, puis le français revient. Un second clic rétablit le français immédiatement. Le clavier permet aussi d’activer le terme avec Entrée ou Espace.

Le repérage est limité aux entrées du lexique de la fiche. Il tient compte des majuscules, des accents et des variantes déclarées. Les expressions les plus longues sont traitées en premier. Les formules, les réponses à révéler, les commandes de l’interface et la section du lexique ne sont pas modifiées.

## Choisir les bons mots

Ajouter un terme seulement s’il aide l’élève à comprendre une idée, une étape du raisonnement ou une consigne présente dans la fiche. Le mot doit être réellement employé dans cette fiche et sa traduction doit conserver son sens mathématique.

Avant de l’ajouter, vérifier ces trois points :

1. L’élève peut-il buter sur ce terme pour comprendre le passage ?
2. La traduction arabe aide-t-elle à saisir l’idée ou l’intuition, au-delà d’une simple répétition du mot français ?
3. Le terme et ses variantes ont-ils le même sens dans chaque occurrence de cette fiche ?

Éviter les mots de liaison, le vocabulaire courant, les lettres et symboles de formule, les mots absents de la fiche et les termes techniques qui n’aident pas à comprendre le cours. Ne pas traduire tous les mots : une sélection courte et utile rend les termes interactifs faciles à reconnaître.

Choisir une expression entière quand le sens dépend de plusieurs mots. Séparer les notions proches lorsque leur traduction ou leur rôle diffère. Par exemple, **dérivation** désigne l’opération — **الاشتقاق** — tandis que **dérivée** désigne la fonction obtenue — **المشتقة**. Le texte autour du terme et la définition du lexique doivent aider l’élève à faire ce lien.

Les variantes sont réservées aux formes réellement équivalentes dans le contexte : pluriel, accord ou formulation très proche. Ne pas ajouter un synonyme qui exige une autre traduction sous la même entrée. Si un mot change de sens selon le contexte, choisir une expression précise ou créer deux entrées distinctes avec des termes suffisamment explicites.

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

## Déclarer le lexique dans un JSON

Le lexique se déclare à la racine du JSON de la fiche, au même niveau que `header` et `sections`. Les fiches se trouvent généralement sous `public/data/<classe>/<chapitre>/revisions/`.

```json
{
  "header": {
    "title": "Révision — Analyse et trigonométrie"
  },
  "lexique": [
    {
      "term": "Dérivation",
      "arabic": "الاشتقاق",
      "definition": "Opération qui construit la dérivée d’une fonction.",
      "variants": ["opération de dérivation", "calcul de dérivation"]
    },
    {
      "term": "Dérivée",
      "arabic": "المشتقة",
      "definition": "Fonction qui aide à étudier la pente et les variations.",
      "variants": ["dérivées", "fonction dérivée"]
    }
  ],
  "sections": []
}
```

| Champ | Obligatoire | Règle |
| --- | --- | --- |
| `term` | Oui | Forme française principale à afficher dans la section Lexique. |
| `arabic` | Oui | Traduction arabe adaptée au sens mathématique de cette fiche. |
| `definition` | Conseillé | Courte explication en français qui éclaire l’idée. |
| `variants` | Non | Tableau de formes françaises équivalentes à repérer dans le texte. |

`fr` peut remplacer `term`, `ar` peut remplacer `arabic`, et `desc` peut remplacer `definition` pour les anciens fichiers. Pour les nouvelles fiches, utiliser les noms canoniques `term`, `arabic`, `definition` et `variants`.

### Règles de rédaction du JSON

- Ajouter une entrée dans le tableau `lexique` pour chaque notion sélectionnée.
- Garder une seule signification par entrée et une traduction arabe cohérente avec le cours.
- Ajouter uniquement des variantes qui peuvent recevoir la même traduction dans ce contexte.
- Écrire les variantes comme des chaînes ordinaires : le repérage gère déjà les différences de casse et d’accent.
- Utiliser des guillemets doubles et séparer les propriétés par des virgules. Le JSON n’accepte pas de commentaires ni de virgule après la dernière entrée.
- Ne pas mettre de formule ou de texte HTML dans `term` ou `variants`.

Après modification, vérifier que le fichier reste un JSON valide et que les termes choisis apparaissent dans le texte de la fiche. Une entrée valide mais jamais employée restera visible dans la section Lexique, sans rendre le texte cliquable.
