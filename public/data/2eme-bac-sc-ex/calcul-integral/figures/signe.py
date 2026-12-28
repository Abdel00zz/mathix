#! type animation
#! description {En haut, la courbe d’une vitesse, positive puis négative puis positive. En bas, un promeneur avance, recule, puis avance encore.}
from manim import *

config.frame_width = 8
config.frame_height = 6.6


class Signe(Scene):
    def construct(self):
        fin = 6.1
        v = lambda t: 1.6 * np.cos(t) + 0.5
        chemin = lambda t: 1.6 * np.sin(t) + 0.5 * t
        t1 = np.arccos(-0.5 / 1.6)
        t2 = 2 * PI - t1

        ax = Axes(x_range=[0, 6.7], y_range=[-1.4, 2.5], x_length=7, y_length=4, tips=True,
                  axis_config={"include_ticks": False, "color": GRAY_B, "stroke_width": 2.5}).shift(1.08 * UP)
        grille = VGroup(*[Line(ax.c2p(i, -1.3), ax.c2p(i, 2.3)) for i in range(1, 7)],
                        *[Line(ax.c2p(0, j), ax.c2p(6.4, j)) for j in (-1, 1, 2)]).set_stroke(BLUE_E, 1.5, 0.55)
        courbe = ax.plot(v, x_range=[0, fin], color=WHITE, stroke_width=5)
        noms = VGroup(MathTex("a", font_size=42).move_to(ax.c2p(-0.02, -0.3) + 0.14 * LEFT), MathTex("b", font_size=42).move_to(ax.c2p(fin, -0.32)))
        t = ValueTracker(0)
        teinte = lambda x: BLUE if v(x) >= 0 else RED

        def aire(g, d):
            d = min(d, t.get_value())
            if d - g < 0.004:
                return VMobject()
            haut = v((g + d) / 2) > 0
            return ax.get_area(courbe, x_range=[g, d], color=[BLUE_E, BLUE] if haut else [RED_E, RED], opacity=[0.3, 0.85], sheen_direction=UP if haut else DOWN)

        aires = [always_redraw(lambda g=g, d=d: aire(g, d)) for g, d in ((0, t1), (t1, t2), (t2, fin))]
        rayon = always_redraw(lambda: VGroup(
            Line(ax.c2p(t.get_value(), 0), ax.c2p(t.get_value(), v(t.get_value())), color=teinte(t.get_value()), stroke_width=5).set_glow(0.2, 0.6),
            GlowDot(ax.c2p(t.get_value(), v(t.get_value())), radius=0.26)))

        # La route du promeneur : chaque trajet laisse sa trace, un étage plus bas.
        x0, k, haut = -3.3, 1.04, -1.7
        place = lambda u, etage: np.array([x0 + k * chemin(u), haut - 0.42 * etage, 0])
        depart = DashedLine([x0, haut + 0.32, 0], [x0, haut - 1.45, 0], color=GRAY_B, stroke_width=3)

        def trace(g, d, etage, c):
            d = min(d, t.get_value())
            return Line(place(g, etage), place(d, etage), color=c, stroke_width=12) if d - g > 0.01 else VMobject()

        trajets = ((0, t1, 0, BLUE), (t1, t2, 1, RED), (t2, fin, 2, BLUE))
        traces = [always_redraw(lambda x=x: trace(*x)) for x in trajets]
        etage = lambda u: 0 if u < t1 else (1 if u < t2 else 2)
        marcheur = always_redraw(lambda: GlowDot(place(t.get_value(), etage(t.get_value())), radius=0.42))
        self.add(grille, *aires, ax, courbe, noms, depart, *traces, rayon, marcheur)

        self.next_section("Au-dessus de l’axe, le promeneur \\textbf{avance}.")
        self.play(t.animate.set_value(t1), run_time=2.6, rate_func=linear)
        self.wait(0.3)

        self.next_section("Au-dessous, il \\textbf{recule} : l’intégrale diminue.")
        self.play(t.animate.set_value(t2), run_time=3, rate_func=linear)
        self.wait(0.3)

        self.next_section("De nouveau au-dessus, il repart en avant.")
        self.play(t.animate.set_value(fin), run_time=2.2, rate_func=linear)
        self.play(FadeOut(rayon), run_time=0.3)

        self.next_section("\\bleu{\\textbf{L’intégrale} : du départ à l’arrivée. \\textbf{L’aire} : tous les pas, mis bout à bout.}")
        l1, l2, l3 = k * chemin(t1), k * (chemin(t1) - chemin(t2)), k * (chemin(fin) - chemin(t2))
        bas = haut - 1.15
        fixes = VGroup(*[Line(place(g, e), place(d, e), color=c, stroke_width=12) for g, d, e, c in trajets])
        self.remove(*traces, marcheur)
        self.add(fixes)
        bouts = [x0, x0 + l1, x0 + l1 + l2, x0 + l1 + l2 + l3]
        rang = VGroup(*[Line([g, bas, 0], [d, bas, 0], color=c, stroke_width=12) for g, d, c in zip(bouts, bouts[1:], (BLUE, RED, BLUE))])
        fleche = Arrow([x0, haut, 0], [x0 + k * chemin(fin), haut, 0], buff=0, color=YELLOW, stroke_width=9, tip_length=0.26).set_glow(0.18, 0.5)
        mots = VGroup(Text("intégrale", font_size=30, color=YELLOW).next_to(fleche, RIGHT, buff=0.28), Text("aire", font_size=30).next_to(rang, UP, buff=0.15, aligned_edge=RIGHT))
        dessus = ax.plot(lambda x: abs(v(x)), x_range=[t1, t2])
        relevee = ax.get_area(dessus, x_range=[t1, t2], color=[RED_E, RED], opacity=[0.3, 0.85], sheen_direction=UP)
        haute = ax.plot(lambda x: -v(x), x_range=[t1, t2], color=RED, stroke_width=5)
        self.play(Transform(fixes, rang), TransformFromCopy(aires[1], relevee), Create(haute), run_time=2)
        self.play(GrowArrow(fleche), FadeIn(mots), run_time=1)
        self.wait(1)
