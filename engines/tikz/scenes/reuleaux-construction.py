#! type animation
#! description {Un compas trace le triangle de Reuleaux. Deux droites d’appui font un demi-tour en restant distantes de quatre unités.}
from manim import *

config.frame_width = 9.6
config.frame_height = 6.4


class ConstructionReuleaux(MovingCameraScene):
    def construct(self):
        cote = 4
        A = 2 * UP
        B = A + 2 * LEFT + 2 * np.sqrt(3) * DOWN
        C = B + cote * RIGHT
        angle = PI / 3

        self.next_section("Partons d’un triangle équilatéral $ABC$ de côté $4$. Ouvrons le compas de $A$ jusqu’à $B$.")
        triangle = Polygon(A, B, C, color=GRAY, stroke_width=2.5)
        trait = TikZ(r"\draw[teal,thick] (0,-0.095) -- (0,0.095);")
        egalites = VGroup(
            trait.copy().rotate(angle).move_to((A + B) / 2),
            trait.copy().rotate(-angle).move_to((A + C) / 2),
            trait.move_to((B + C) / 2),
        )
        sommets = VGroup(*[Dot(p, radius=0.073, color=WHITE) for p in (A, B, C)])
        noms = VGroup(
            MathTex("A").move_to(A + 0.43 * UP),
            MathTex("B").move_to(B + 0.32 * DL),
            MathTex("C").move_to(C + 0.32 * DR),
        )
        compas = Line(A, B, stroke_width=4.3, color=ORANGE)
        self.play(Create(triangle), FadeIn(sommets), FadeIn(noms), run_time=1.4)
        self.play(FadeIn(egalites), run_time=0.45)
        self.wait(0.85)
        self.play(FadeOut(egalites), Create(compas), run_time=0.85)
        self.wait(0.65)

        self.next_section(r"Traçons l’arc $BC$ de centre $A$. Répétons le geste depuis $C$ puis $B$, sans changer l’ouverture. Voici le triangle de Reuleaux.")
        # La même tige pivote alternativement autour de ses deux extrémités.
        bc = Arc(radius=cote, arc_center=A, start_angle=-2 * angle, angle=angle, color=TEAL, stroke_width=4.5)
        ab = Arc(radius=cote, arc_center=C, start_angle=2 * angle, angle=angle, color=TEAL, stroke_width=4.5)
        ca = Arc(radius=cote, arc_center=B, start_angle=0, angle=angle, color=TEAL, stroke_width=4.5)
        forme = ArcPolygonFromArcs(bc, ca, ab, stroke_width=0, fill_color=TEAL, fill_opacity=0.12)
        for centre, arc in [(A, bc), (C, ab), (B, ca)]:
            pivot = Dot(centre, radius=0.095, color=ORANGE)
            self.play(FadeIn(pivot), run_time=0.15)
            self.play(Rotate(compas, angle=angle, about_point=centre), Create(arc), run_time=1.75)
            self.play(FadeOut(pivot), run_time=0.15)
        self.play(FadeIn(forme), FadeOut(compas), run_time=0.65)
        self.wait(0.85)

        self.next_section(r"Pour $M$ sur l’arc $BC$, le rayon $AM$ est perpendiculaire aux deux droites d’appui. Leur distance vaut donc $AM=4$.")
        self.play(FadeOut(triangle), FadeOut(noms), FadeOut(sommets), self.camera.frame.animate.scale(1.16), run_time=0.9)
        tour = ValueTracker(0)

        def mesure():
            t = tour.get_value()
            u = np.sin(t) * RIGHT + np.cos(t) * DOWN
            v = np.cos(t) * RIGHT + np.sin(t) * UP
            # De -30° à 150°, le sommet fixe alterne entre les deux appuis.
            if t <= PI / 6:
                p, q = A, A + cote * u
            elif t <= PI / 2:
                p, q = C - cote * u, C
            else:
                p, q = B, B + cote * u
            # Centrer les traits sur la projection de l'origine empêche les
            # droites de glisser latéralement quand le point de contact change.
            h = (p[0] * u[0] + p[1] * u[1]) * u
            k = h + cote * u
            # Marquer les angles droits à l'extérieur pour dégager les arcs.
            a, b = 0.21 * u, 0.21 * v
            return VGroup(
                Line(h - 2.6 * v, h + 2.6 * v, color=BLUE, stroke_width=3),
                Line(k - 2.6 * v, k + 2.6 * v, color=BLUE, stroke_width=3),
                Line(p, q, color=ORANGE, stroke_width=4.2),
                Line(p, p - a, stroke_width=2.3),
                Line(p - a, p - a + b, stroke_width=2.3),
                Line(p + b, p - a + b, stroke_width=2.3),
                Line(q, q + a, stroke_width=2.3),
                Line(q + a, q + a - b, stroke_width=2.3),
                Line(q - b, q + a - b, stroke_width=2.3),
                Dot(p, color=ORANGE, radius=0.085),
                Dot(q, color=ORANGE, radius=0.085),
            )

        appuis = always_redraw(mesure)
        nom_a = MathTex("A")
        nom_m = MathTex("M", color=ORANGE)

        def etiquette(distance, retrait):
            t = tour.get_value()
            u = np.sin(t) * RIGHT + np.cos(t) * DOWN
            v = np.cos(t) * RIGHT + np.sin(t) * UP
            return A + distance * u + retrait * v

        nom_a.add_updater(lambda m: m.move_to(etiquette(-0.48, -0.24)))
        nom_m.add_updater(lambda m: m.move_to(etiquette(cote + 0.48, 0.24)))
        self.play(FadeIn(appuis), FadeIn(nom_a), FadeIn(nom_m), run_time=0.7)
        self.play(tour.animate.set_value(PI / 8), run_time=1.85)
        self.play(tour.animate.set_value(-PI / 6), run_time=2.85)
        self.wait(0.45)

        self.next_section(r"Chaque arc couvre $60^\circ$. À eux trois, ils couvrent les $180^\circ$ d’un demi-tour. La largeur vaut $4$ dans toutes les directions.")
        self.play(FadeOut(nom_a), FadeOut(nom_m), run_time=0.45)
        self.play(tour.animate.set_value(5 * PI / 6), run_time=8, rate_func=rate_functions.ease_in_out_sine)
        self.wait(1.1)
