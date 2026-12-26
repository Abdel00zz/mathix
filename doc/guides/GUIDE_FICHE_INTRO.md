# Guide de l'introduction d'une fiche

L'introduction donne envie d'ouvrir le chapitre. Elle part d'une situation que l'élève connaît et finit sur la question
que le chapitre va résoudre. Elle ne contient ni définition, ni formule du cours, ni trou, ni figure : l'élève ne connaît
pas encore les notions.

> **Changement de format.** Les anciennes fiches écrivaient des blocs `"type": "intro"`, dans une première section sans
> titre et en tête de chaque section. Ce format est refusé par les tests. L'introduction s'écrit maintenant dans `accueil`,
> et l'ouverture d'une section est une `idee` sans titre.

## 1. L'introduction du chapitre : `accueil`

Elle est à la racine de la fiche, avant `sections` :

```json
{
  "accueil": {
    "intro": [
      "Un séisme de magnitude $6$ fait vibrer le sol dix fois plus qu’un séisme de magnitude $5$. Un de plus sur l’échelle, dix fois plus sur le terrain !",
      "Le logarithme range des nombres immenses sur une petite échelle : séismes, sons, acidité. Et il change les produits en sommes."
    ],
    "portrait": {
      "photo": true,
      "name": "Sismographe",
      "dates": "Wikimedia Commons · CC BY-SA 3.0",
      "src": "https://upload.wikimedia.org/wikipedia/commons/thumb/0/0f/Kinemetrics_seismograph.jpg/500px-Kinemetrics_seismograph.jpg",
      "alt": "Sismographe"
    }
  }
}
```

| Champ | Règle |
|---|---|
| `intro` | deux ou trois paragraphes, d'une à trois phrases courtes |
| `portrait.photo` | `true` pour la photo d'une situation, en couleur ; absent pour le portrait gris d'un savant |
| `portrait.name` | ce que montre la photo, ou le nom du savant |
| `portrait.dates` | l'auteur et la licence d'une photo, ou les dates du savant |
| `portrait.src` | une image libre de droits, dont l'adresse a été **vérifiée** ; jamais une adresse devinée |
| `portrait.alt` | ce qu'on voit, en quelques mots |

### Construire le texte

1. **Une situation précise**, prise dans la technologie, l'astronomie, la physique, le sport, la musique ou la vie de tous
   les jours. Un nombre vrai vaut mieux qu'un adjectif.
2. **Ce que le chapitre apporte**, avec les mots de tous les jours.
3. **La question**, quand elle vient naturellement.

Environ une fiche sur dix garde un savant, quand son histoire est elle-même la motivation. Tout fait cité est vérifié : date,
grandeur, nom.

| À éviter | Mieux |
|---|---|
| « Le logarithme est une notion fondamentale des mathématiques. » | « Un de plus sur l'échelle, dix fois plus sur le terrain ! » |
| annoncer le plan : « Nous verrons d'abord… » | poser la question à laquelle le chapitre répond |
| employer un mot défini plus loin | dire la même chose avec un exemple |

## 2. L'ouverture d'une section

Si le passage d'une section à l'autre n'est pas évident, la première `idee` n'a pas de titre et fait le lien en une ou deux
phrases :

```json
{ "type": "idee", "body": ["La fonction $x\\mapsto\\dfrac1x$ est continue sur $\\left]0\\,;+\\infty\\right[$ : elle y a des primitives. Une seule s’annule en $1$ : c’est elle qu’on étudie ici."] }
```

Elle part de ce que l'élève sait déjà et nomme ce qu'on cherche. Sans rien à dire de plus que le titre, on s'en passe.

## 3. Vérifier

```bash
node scripts/check-revision.mjs public/data/<classe>/<chapitre>/revisions/<fiche>.json
```

Puis regarder le haut de la fiche sur téléphone : la photo passe au-dessus du texte et le premier paragraphe se lit sans
défiler.
