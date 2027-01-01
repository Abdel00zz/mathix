#! description {Les huit parties d'un ensemble de trois éléments se placent aux sommets d'un cube. Chaque nouvel élément double la figure. Puis la caméra recule : chaque infini devient un point dans un infini plus grand.}
class Parties(ThreeDScene):
    def construct(self):
        S = [ValueTracker(0.0) for _ in range(4)]
        r = 1.5 * TOUT

        def sommet(b):
            q = p(*[(2 * b[i] - 1) * S[i].get_value() for i in range(3)])
            return r * q * (1 + 0.42 * (2 * b[3] - 1) * S[3].get_value())
        B = [(i & 1, i >> 1 & 1, i >> 2 & 1, i >> 3 & 1) for i in range(16)]
        C = [CIEL, OR, CORAIL, VIOLET]

        def figure():
            g = VGroup()
            for b in B:
                if any(b[i] and S[i].get_value() < 0.001 for i in range(4)):
                    continue
                for i in range(4):
                    if b[i] == 0 and S[i].get_value() > 0.001:
                        g.add(Line(sommet(b), sommet(tuple(1 if j == i else b[j] for j in range(4))), color=C[i], stroke_width=6))
                g.add(Sphere(center=sommet(b), radius=0.11, lisse=True, resolution=(8, 12), fill_color=IVOIRE, stroke_opacity=0, contour=0))
            return g
        self.set_camera_orientation(phi=68 * D, theta=-62 * D, zoom=1)
        self.next_section("Une partie de $E$ choisit certains éléments. Chaque nouvel élément double le nombre de parties.")
        self.add(always_redraw(figure))
        self.wait(0.8)
        for i in range(3):
            self.add_sound(f"cloche {2 + i}")
            self.play(S[i].animate.set_value(1), run_time=1.1, rate_func=DOUX)
            self.wait(0.35)
        self.wait(0.4)

        noms = [(r"\varnothing", (0, 0, 0)), (r"\{a\}", (1, 0, 0)), (r"\{b\}", (0, 1, 0)), (r"\{c\}", (0, 0, 1)), (r"\{a;b\}", (1, 1, 0)), (r"\{a;c\}", (1, 0, 1)), (r"\{b;c\}", (0, 1, 1)), (r"\{a;b;c\}", (1, 1, 1))]
        L = VGroup(*[lettre(t, 44, IVOIRE, 1.32 * r * p(*[2 * v - 1 for v in b])) for t, b in noms])
        self.next_section(r"\definition{Les \textbf{parties} de $E$ forment un ensemble, noté $\mathcal{P}(E)$. Avec $3$ éléments, il en a $8$.}")
        self.play(FadeIn(L, lag_ratio=0.1), run_time=1.0)
        self.add_sound("glisse 2 5 4")
        self.move_camera(theta=-36 * D, run_time=4.2, rate_func=DOUX)

        self.next_section("Un quatrième élément double encore la figure : $16$ parties.")
        self.play(FadeOut(L), run_time=0.4)
        self.add_sound("cloche 6")
        self.play(S[3].animate.set_value(1), run_time=1.6, rate_func=DOUX)
        self.move_camera(theta=10 * D, run_time=2.6, rate_func=DOUX)

        self.next_section(r"\propriete{Théorème de Cantor : $\mathcal{P}(E)$ est toujours \textbf{plus grand} que $E$, même si $E$ est infini.}")
        self.add_sound("accord 4")
        self.move_camera(theta=42 * D, run_time=5.0, rate_func=DOUX)

        self.next_section("On monte alors sans fin. Chaque infini devient un point dans un infini plus grand.")
        self.clear()
        self.set_camera_orientation(phi=0, theta=-90 * D, zoom=1, frame_center=ORIGIN)
        g = VGroup()
        noms = [r"\mathbb{N}", r"\mathcal{P}(\mathbb{N})", r"\mathcal{P}(\mathcal{P}(\mathbb{N}))"]
        for i, c in ((2, CORAIL), (1, OR), (0, CIEL)):
            R = 1.25 * TOUT * 6.0 ** i
            g.add(Circle(radius=R, color=c, stroke_width=5, fill_color=c, fill_opacity=0.16))
            g.add(MathTex(noms[i], font_size=(66, 46, 34)[i] * 6.0 ** i, color=c).move_to(p(0, 0 if i == 0 else -0.6 * R)).couche("texte"))
            if i < 2:
                g.add(*[Dot(polaire(R * 6 * d, a), radius=0.045 * R * 6, color=c).set_opacity(0.55) for d, a in ((0.5, 20), (0.55, 75), (0.5, 128), (0.6, 175), (0.72, 48), (0.75, 105), (0.74, 152), (0.62, 335), (0.6, 208), (0.8, 5))])
        self.play(FadeIn(g), run_time=0.7)
        self.wait(0.9)
        self.add_sound("glisse 5 2 5")
        self.move_camera(zoom=1 / 6, run_time=2.2, rate_func=DOUX)
        self.wait(0.5)
        self.move_camera(zoom=1 / 15, run_time=2.0, rate_func=DOUX)
        self.wait(1.0)

        self.next_section("Existe-t-il une taille entre $\\mathbb{N}$ et $\\mathbb{R}$ ? Les règles habituelles des mathématiques ne permettent pas de trancher.")
        self.add_sound("accord 2")
        self.wait(6.0)
