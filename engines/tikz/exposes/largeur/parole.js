// Le texte dit sous la figure, dans la vidéo : le moteur Manim le compose comme LaTeX, phrase et formules ensemble.
// Une bande de 1920 × 200 points à l'échelle de la vidéo, sur fond transparent ; les lettres y sont des tracés.
import { ouvrirManim } from '../../src/manim/moteur.js';

/** Mots d'une phrase ; une formule `$…$` et une ponctuation haute ne quittent pas leur mot. */
const mots = (s) => s.replace(/ ([:;?!»])/g, '\u202f$1').match(/(?:\$[^$]*\$|\S)+/g);

export const scene = (titre, phrase) => String.raw`from manim import *

config.frame_width = 19.2
config.frame_height = 2


class Parole(Scene):
    def construct(self):
        def ligne(tex, y, taille, teinte):
            # Le « x » donne la ligne de base : une lettre à jambage ne fait pas monter le texte.
            t = Tex("x", tex, font_size=taille, color=teinte)
            t.shift(UP * (y - t[0].get_bottom()[1]))
            t[1].set_x(0)
            self.add(t[1])

        ligne(${JSON.stringify(`\\textbf{${titre}}`)}, 0.58, 35, "#006f66")
        mots = ${JSON.stringify(mots(phrase))}
        larges = [Tex(m, font_size=40).width + 0.14 for m in mots]
        if sum(larges) < 16.8:
            ligne(" ".join(mots), -0.24, 40, "#17273c")
        else:
            # Deux lignes voisines en longueur, coupées de préférence après une phrase et jamais devant une formule.
            def ecart(i):
                return abs(sum(larges[:i]) - sum(larges[i:])) + (0 if mots[i - 1][-1] == "." else 4) + (9 if mots[i][0] == "$" else 0)
            i = min(range(1, len(mots)), key=ecart)
            ligne(" ".join(mots[:i]), -0.04, 40, "#17273c")
            ligne(" ".join(mots[i:]), -0.57, 40, "#17273c")
`;

/** Rend `pose(ctx, k)`, qui écrit la bande en bas de l'image, `k` points de vidéo pour un point du cadre 1920 × 1080. */
export async function parole(titre, phrase) {
  const film = await ouvrirManim(scene(titre, phrase)), g = document.createElement('canvas').getContext('2d');
  let prete = 0;
  return {
    pose(ctx, k) {
      if (prete !== k) { Object.assign(g.canvas, { width: Math.round(1920 * k), height: Math.round(200 * k) }); film.dessine(g, 0, true); prete = k; }
      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.drawImage(g.canvas, 0, Math.round(880 * k));
      ctx.setTransform(k, 0, 0, k, 0, 0);
    },
    ferme: film.ferme,
  };
}
