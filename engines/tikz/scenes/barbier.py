#! type animation
#! description {Les contours d’un disque et de deux polygones de Reuleaux de même largeur se déroulent sur trois lignes graduées. Les trois longueurs coïncident.}
from manim import *

config.frame_width = 9.6
config.frame_height = 6.4


class Barbier(Scene):
    def construct(self):
        # Unité commune de la maquette. Les trois formes ont une largeur de 4.
        unite = 0.39
        d = 4 * unite
        depart = -1.59
        abscisse = -3.13
        avance = ValueTracker(0)
        lignes = [(1, 2.04, BLUE), (3, 0, TEAL), (5, -2.04, PURPLE)]

        def geometrie(n, y):
            # Le cercle a un seul tour complet. Les autres formes ont n arcs
            # de rayon d centrés aux sommets opposés du polygone régulier.
            if n == 1:
                return [(np.array([abscisse, y, 0]), d/2, PI/2, TAU)]
            r = d/(2*np.cos(PI/(2*n)))
            g = np.array([abscisse, y+d/2-r, 0])
            arcs = []
            for k in range(n):
                a = PI/2 + (2*k+1)*PI/n
                p = g - r*np.array([np.cos(a), np.sin(a), 0])
                arcs.append((p, d, a-PI/(2*n), PI/n))
            return arcs

        patrons = [geometrie(n, y) for n, y, couleur in lignes]

        def contour(arc, fraction, couleur, largeur):
            p, r, a, t = arc
            return Arc(arc_center=p, radius=r, start_angle=a, angle=t*fraction,
                       stroke_width=largeur, color=couleur)

        def repere(x, y):
            return Line([x, y-0.11, 0], [x, y+0.11, 0], color=GRAY, stroke_width=2)

        def parcours():
            dessin = VGroup()
            for i in range(3):
                n, y, couleur = lignes[i]
                x = depart
                for k in range(n):
                    arc = patrons[i][k]
                    part = min(1, max(0, n*avance.get_value()-k))
                    if part > 0:
                        dessin.add(contour(arc, part, couleur, 5))
                        # Reporter la longueur de l'arc parcouru, sans imposer
                        # à l'avance une extrémité commune aux trois lignes.
                        fin = x + arc[1]*arc[3]*part
                        dessin.add(Line([x, y, 0], [fin, y, 0], color=couleur, stroke_width=5))
                        if k > 0:
                            dessin.add(Dot([x, y, 0], radius=0.04, color=BLACK))
                        x = fin
                j = min(n-1, int(n*avance.get_value()))
                p, r, a, t = patrons[i][j]
                u = a + t*(n*avance.get_value()-j)
                dessin.add(Dot(p+r*np.array([np.cos(u), np.sin(u), 0]), radius=0.074, color=ORANGE))
                dessin.add(Dot([x, y, 0], radius=0.074, color=ORANGE))
            return dessin

        self.next_section("Un disque, un triangle et un pentagone de Reuleaux ont la même largeur. Lequel a le plus long contour ?")
        for i in range(3):
            n, y, couleur = lignes[i]
            bord = [contour(arc, 1, couleur, 2) for arc in patrons[i]]
            self.add(ArcPolygonFromArcs(*bord, color=couleur, stroke_width=2, fill_opacity=0.1))
            self.add(Line([depart, y, 0], [3.88, y, 0], color=GRAY_D, stroke_width=1.5))
            self.add(repere(depart, y))
            for k in range(1, 4):
                self.add(repere(depart+k*d, y))
        self.add(always_redraw(parcours))
        self.wait(3.6)
        self.next_section(r"Chaque graduation vaut une largeur. Le triangle a trois arcs de rayon $4$ et d’angle $\pi/3$. Chaque arc mesure $4\pi/3$.")
        self.play(avance.animate.set_value(1/3), run_time=3.75, rate_func=linear)
        self.wait(1.4)
        self.next_section(r"Le pentagone a cinq arcs d’angle $\pi/5$. Ses cinq morceaux réunis mesurent aussi $4\pi$. Comparons avec le disque.")
        self.play(avance.animate.set_value(1), run_time=7.5, rate_func=linear)
        self.next_section(r"Les trois contours mesurent $4\pi$. Pour toute figure plane convexe de largeur constante $d$, le théorème de Barbier donne $P = \pi d$.")
        x = depart + PI*d
        self.play(Create(DashedLine([x, 2.58, 0], [x, -2.58, 0], color=ORANGE, stroke_width=2.1,
                                    dash_length=0.09)), run_time=1.3)
        self.wait(3.6)
