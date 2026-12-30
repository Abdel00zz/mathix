// Les légendes de lecture viennent directement des self.next_section des scènes.
import largeur from '../../scenes/largeur.py';
import construction from '../../scenes/reuleaux-construction.py';
import carre from '../../scenes/reuleaux-carre.py';
import barbier from '../../scenes/barbier.py';

export const chapitres = [
  {
    nom: 'Mesurer', fichier: 'largeur', code: largeur, depart: 1.2,
    titre: 'Le disque est-il seul à garder la même largeur ?',
    etapes: ['Deux règles parallèles', 'Une coïncidence à $\\mathbf{90^\\circ}$', 'Un tour complet'],
    geste: 'Faites tourner les deux figures. Observez la distance entre les règles grises.',
    pauses: [0, 6, 12], vues: [1.2], legende: 'À $18^\\circ$, la largeur de l’ellipse vaut environ $2{,}68$. Celle du triangle de Reuleaux vaut $4$.',
    notions: [
      ['Mesurer dans une direction', 'Imaginez deux livres debout qui serrent un objet. Leurs couvertures sont parallèles. La distance entre elles mesure la largeur de l’objet dans la direction perpendiculaire aux couvertures. Si cette distance reste la même quand l’objet tourne, sa largeur est constante. Dans la figure, on mesure verticalement.'],
      ['Comparer les extrêmes', 'L’ellipse a des axes de longueurs $4$ et $2{,}5$. Au départ, sa largeur verticale vaut $2{,}5$. Après un quart de tour, elle vaut $4$. Le triangle de Reuleaux mesure $4$ dans ces deux positions.'],
      ['Question de départ', 'Deux mesures identiques suffisent-elles pour conclure ? Imaginez un carré de côté $4$. Il donne aussi $4$ dans deux directions perpendiculaires. À $45^\\circ$, sa largeur atteint pourtant sa diagonale, soit $4\\sqrt{2}$.'],
    ],
  },
  {
    nom: 'Construire', fichier: 'reuleaux-construction', code: construction, depart: 2.1,
    titre: 'Pourquoi l’écart reste-t-il égal à 4 ?',
    etapes: ['Un triangle équilatéral', 'Trois arcs au compas', 'Un rayon entre deux appuis', 'Toutes les directions'],
    geste: 'Suivez la pointe du compas, puis le segment qui relie les deux appuis.',
    pauses: [2.1, 7.25, 15.25, 23.05], vues: [11.4, 15.25], legende: 'À gauche, les trois arcs de rayon $4$. À droite, les deux appuis perpendiculaires à $AM$.',
    notions: [
      ['Construire avec une seule ouverture', 'Tracez un triangle équilatéral $ABC$ de côté $4$. Avec cette ouverture, tracez le petit arc $BC$ de centre $A$, puis les deux autres arcs. Le triangle de Reuleaux est l’intersection de ces trois disques.'],
      ['Justifier les deux appuis', 'Prenez $M$ sur l’arc $BC$. La figure est dans le disque de centre $A$, donc elle reste en deçà de la tangente en $M$. Pour tout point $X$ de la figure distinct de $A$, on a $BX\\leq BA$ et $CX\\leq CA$. Les angles $BAX$ et $CAX$ sont donc aigus ou droits. Comme $AM$ est entre $AB$ et $AC$, l’angle $MAX$ est aussi aigu ou droit. La figure reste ainsi du côté de $M$ par rapport à la perpendiculaire en $A$.'],
      ['Passer du rayon à la largeur', 'Ces deux appuis sont distants de $AM=4$. Les trois secteurs de $60^\\circ$ se suivent sans lacune quand on identifie les directions opposées. Ils couvrent un demi-tour, donc toutes les directions de mesure.'],
    ],
  },
  {
    nom: 'Tourner', fichier: 'reuleaux-carre', code: carre, depart: 0.65,
    titre: 'Peut-on tourner en touchant les quatre côtés ?',
    etapes: ['Quatre contacts à la fois', 'Un centre en mouvement', 'Les coins inaccessibles'],
    geste: 'Suivez les quatre points bleus. La loupe révèle ensuite le trajet du centre et le coin du carré.',
    pauses: [3, 16.1, 22], vues: [16.1, 22], legende: 'La loupe montre le trajet du centre, puis l’écart entre le sommet et le coin du carré.',
    notions: [
      ['Placer quatre règles', 'Les largeurs horizontale et verticale valent toujours $4$. Pour chaque orientation, déplacez la figure jusqu’à ce qu’elle touche le bord gauche et le bas du carré de côté $4$. Elle touche alors aussi les deux autres côtés.'],
      ['Regarder le centre', 'Du centre du triangle équilatéral à un sommet, la distance vaut $4/\\sqrt{3}\\approx2{,}31$. Si ce centre restait au milieu du carré, le sommet pointé vers le haut dépasserait le bord, situé à $2$. Le triangle doit donc glisser en tournant.'],
      ['Peut-on atteindre un coin ?', 'Pour entrer dans un coin, la figure devrait tenir dans un angle de $90^\\circ$. Or ses trois sommets ont un angle intérieur de $120^\\circ$ entre les tangentes aux arcs. Même un sommet ne rentre donc pas dans le coin.'],
    ],
  },
  {
    nom: 'Dérouler', fichier: 'barbier', code: barbier, depart: 0,
    titre: 'Quel contour est le plus long ?',
    etapes: ['Trois contours à comparer', 'Un arc sur trois', 'Cinq arcs plus courts', 'Le théorème de Barbier'],
    geste: 'Avant de lancer la lecture, classez les trois périmètres. Une graduation représente une largeur.',
    pauses: [0, 7.35, 12.5, 19], vues: [19], legende: 'Les trois contours dépassent de peu trois graduations. Chacune vaut une largeur.',
    notions: [
      ['Compter les arcs', 'Pour une largeur $d$, le disque a pour rayon $d/2$. Son périmètre vaut $\\pi d$. Le triangle de Reuleaux a trois arcs de rayon $d$ et d’angle $\\pi/3$ radians. Leur longueur totale vaut $3\\times d\\times\\pi/3=\\pi d$.'],
      ['Vérifier sur le pentagone', 'Ses cinq arcs, chacun de rayon $d$, ont un angle de $\\pi/5$ radians. On retrouve $5\\times d\\times\\pi/5=\\pi d$. Pour $d=4$, les trois périmètres valent donc $4\\pi\\approx12{,}57$.'],
      ['Le théorème de Barbier', 'Toute figure plane convexe de largeur constante $d$ a pour périmètre $P=\\pi d$. Les calculs précédents vérifient trois cas de ce théorème. Ainsi, un ruban de $7\\pi$ cm entoure exactement une telle figure de largeur $7$ cm, quelle que soit sa forme.'],
    ],
  },
];
