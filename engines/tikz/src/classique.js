/* `\usetikzlibrary{classique}` : le dessin de manuel, tel que TikZ le trace depuis toujours.
   Flèches LaTeX pleines, une courbe bleue, une seconde rouge, des reports en fins tirets noirs.
   Avec `\repere[classique]`, toutes les figures d'une leçon ont la même main. */
export const CLASSIQUE = `>=latex,
  courbe/.style={blue!82!black,line width=1.15pt,line cap=round,line join=round},
  seconde/.style={red!94!black,line width=1.15pt,line cap=round,line join=round},
  mobile/.style={red!94!black},
  encre/.style={blue!82!black},
  appui/.style={black!62,line width=.45pt,dash pattern=on 2.6pt off 2.2pt},
  report/.style={red!94!black,line width=.6pt,dash pattern=on 2.6pt off 2.2pt},
  plage/.style={red!94!black,line width=2.6pt,line cap=butt},
  cote/.style={<->,black!80,line width=.5pt},
  vide/.style={fill=white,line width=.9pt}`;
export const estClassique = noms => /(?:^|,)\s*classique\s*(?:,|$)/.test(noms);
