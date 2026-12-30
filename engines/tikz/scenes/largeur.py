#! type dynamique
#! description {Une ellipse et un triangle de Reuleaux tournent entre deux paires de droites horizontales. Les points orange indiquent les contacts.}
#! curseur angle [0:360:0.1] lecture {Angle en degrés}
from manim import *

config.frame_width = 10.4
config.frame_height = 5.7


class Largeur(Scene):
    def construct(self):
        angle = ValueTracker(0)
        a = 2
        b = 1.25
        cote = 4
        rayon = cote / np.sqrt(3)
        x1, x2 = -2.55, 2.55

        def regle(x, y):
            return Line([x - 2.29, y, 0], [x + 2.29, y, 0], color=GRAY_B, stroke_width=2.5)

        def contact(x, y):
            return Dot([x, y, 0], radius=0.077, color=ORANGE)

        # Le moteur mesure les extrêmes des courbes de Bézier après rotation.
        def mesure(objet, x):
            return DecimalNumber(objet.get_height(), num_decimal_places=2,
                                 font_size=39, color=WHITE).move_to([x, -2.5, 0])

        def comparer():
            t = angle.get_value() * DEGREES
            s = np.sin(t)
            c = np.cos(t)
            ovale = Ellipse(width=2*a, height=2*b, color=BLUE, stroke_width=4,
                            fill_opacity=0.13).rotate(t, about_point=ORIGIN).shift(x1 * RIGHT)
            # Maximum vertical de l'ellipse tournée et abscisse du point de contact.
            h = np.sqrt((a*s)**2 + (b*c)**2)
            x = (a*a - b*b)*s*c/h
            axe = Line([-a, 0, 0], [a, 0, 0], color=BLUE_B, stroke_width=1.8)
            axe.rotate(t, about_point=ORIGIN).shift(x1 * RIGHT)
            gauche = VGroup(ovale, axe, Dot(x1 * RIGHT, color=BLUE_D, radius=0.044),
                            regle(x1, h), regle(x1, -h), contact(x1+x, h), contact(x1-x, -h),
                            mesure(ovale, x1))

            # Les sommets sont rangés dans le sens direct. À chaque instant,
            # un sommet et le point opposé de l'arc donnent les deux appuis.
            sommets = [[-rayon*np.sin(t + k*TAU/3), rayon*np.cos(t + k*TAU/3), 0] for k in range(3)]
            p = sommets[0]
            for q in sommets[1:]:
                if abs(q[1]) > abs(p[1]):
                    p = q
            dy = (cote/2 if p[1] > 0 else -cote/2) - p[1]
            A, B, C = [[v[0]+x2, v[1]+dy, 0] for v in sommets]
            arcs = [ArcBetweenPoints(u, v, angle=PI/3) for u, v in [(A, B), (B, C), (C, A)]]
            forme = ArcPolygonFromArcs(*arcs, color=TEAL_D, stroke_width=4, fill_opacity=0.16)
            triangle = Polygon(A, B, C, color=TEAL_B, fill_opacity=0, stroke_width=1.6)
            normale = Line([x2+p[0], -2, 0], [x2+p[0], 2, 0], color=ORANGE, stroke_width=2)
            droite = VGroup(forme, triangle, normale, regle(x2, 2), regle(x2, -2),
                            contact(x2+p[0], 2), contact(x2+p[0], -2), mesure(forme, x2))
            return VGroup(gauche, droite)

        self.next_section("La largeur est la distance entre deux droites parallèles qui encadrent la figure et la touchent. Suivez les contacts orange.")
        self.add(always_redraw(comparer))
        self.play(angle.animate.set_value(90), run_time=6, rate_func=linear)
        self.next_section("À un quart de tour, les deux largeurs valent $4$. Continuez la rotation. Quelle paire de droites doit se rapprocher ?")
        self.play(angle.animate.set_value(180), run_time=6, rate_func=linear)
        self.next_section(r"La largeur de l’ellipse varie de $2{,}5$ à $4$. Celle du triangle de Reuleaux reste égale à $4$. Il faut encore le démontrer.")
        self.play(angle.animate.set_value(360), run_time=12, rate_func=linear)
