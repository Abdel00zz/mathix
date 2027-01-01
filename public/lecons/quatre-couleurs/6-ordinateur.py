#! description {Mille neuf cent trente-six petites cases s'allument une à une : les cas vérifiés par l'ordinateur. Puis la carte entière brille avec quatre couleurs. Enfin, un anneau porte sept régions qui se touchent toutes.}
SEPT = ["#4FA9E3", "#FFC95C", "#FF8069", "#A78BFA", "#FFF0D6", "#F29BC4", "#2C5FC0"]


class Ordinateur(ThreeDScene):
    def construct(self):
        self.set_camera_orientation(phi=0, theta=-90 * DEGREES, zoom=1)
        n, c = 44, 4.9 / 44  # 44 × 44 = 1936
        x = ValueTracker(0.0)
        y0 = 0.35

        def cases():
            t = x.get_value()
            l = int(t // n)
            r = VGroup()
            if l < n:
                r.add(Rectangle(width=n * c, height=(n - l) * c, stroke_width=0, fill_opacity=1, fill_color="#1C2F60").move_to(p(0, y0 - l * c / 2)))
            m = t - n * l
            if m > 0.01:
                r.add(Rectangle(width=m * c, height=c, stroke_width=0, fill_opacity=1, fill_color=IVOIRE).move_to(p(-n * c / 2 + m * c / 2, y0 + n * c / 2 - (l + 0.5) * c)))
            return r
        fond = Square(n * c, stroke_width=0, fill_opacity=1, fill_color=[TEINTES[1], TEINTES[2], TEINTES[3], TEINTES[0]]).move_to(p(0, y0))
        gris = VGroup(*[Line(p(-n * c / 2, y0 + (i - n / 2) * c), p(n * c / 2, y0 + (i - n / 2) * c), color=NUIT, stroke_width=1.6) for i in range(n + 1)],
                      *[Line(p((i - n / 2) * c, y0 - n * c / 2), p((i - n / 2) * c, y0 + n * c / 2), color=NUIT, stroke_width=1.6) for i in range(n + 1)]).couche("devant")
        q = always_redraw(cases)
        nb = always_redraw(lambda: lettre(str(int(x.get_value())), 48, TEINTES[1], p(0, y0 - n * c / 2 - 0.42)))
        self.next_section("En $1976$, Appel et Haken ramènent toutes les cartes à $1936$ cas.")
        self.add(fond, q, gris, nb)
        self.wait(0.6)
        self.add_sound("glisse 2 7 5")
        self.play(x.animate.set_value(1936), run_time=4.6, rate_func=linear)
        self.wait(0.4)

        self.next_section("Un ordinateur les vérifie en $1200$ heures. C’est la première grande preuve de ce genre.")
        self.add_sound("accord 2")
        self.wait(4.6)

        self.next_section(r"\propriete{Théorème des quatre couleurs. \textbf{Quatre} couleurs suffisent pour toute carte plane.}")
        self.clear()
        k = 1.28 * TOUT
        g = VGroup(*[region(i, TEINTES[COULEUR[i]], k=k) for i in range(16)])
        self.add_sound("accord 5")
        self.play(FadeIn(g, lag_ratio=0.08), run_time=1.6)
        self.wait(3.2)

        self.next_section("En $2005$, un programme contrôle chaque ligne d’une preuve plus courte.")
        self.wait(3.8)

        self.next_section("Sur un anneau, la règle change. Ici, sept régions se touchent toutes deux à deux.")
        self.clear()
        self.set_camera_orientation(phi=50 * DEGREES, theta=-70 * DEGREES, zoom=1.25 * TOUT)
        t = anneau(1.75, 0.86)
        self.add_sound("glisse 2 6 4")
        self.play(FadeIn(t), run_time=0.7)
        self.play(Rotate(t, 2.2, axis=OUT, about_point=ORIGIN), run_time=4.6, rate_func=DOUX)

        self.next_section(r"\propriete{Sur un anneau, \textbf{sept} couleurs suffisent toujours, et parfois il les faut toutes.}")
        self.add_sound("accord 3")
        self.move_camera(phi=26 * DEGREES, added_anims=[Rotate(t, 1.2, axis=OUT, about_point=ORIGIN)], run_time=2.8, rate_func=DOUX)
        self.move_camera(phi=62 * DEGREES, added_anims=[Rotate(t, 1.2, axis=OUT, about_point=ORIGIN)], run_time=2.8, rate_func=DOUX)


def anneau(R, r):
    """Un anneau couvert de sept hexagones. Chacun touche les six autres."""
    def sur(a, b, e=1.0):
        # (a, b) : place dans le pavage ; (1, 2) fait un tour du tube, (2, -3) un tour de l'anneau
        u, v = TAU * (2 * a - b) / 7, TAU * (3 * a + 2 * b) / 7
        return p((R + e * r * np.cos(v)) * np.cos(u), (R + e * r * np.cos(v)) * np.sin(u), e * r * np.sin(v))
    # les six coins d'une case, autour de son centre
    H = [(1 / 3, 1 / 3), (-1 / 3, 2 / 3), (-2 / 3, 1 / 3), (-1 / 3, -1 / 3), (1 / 3, -2 / 3), (2 / 3, -1 / 3)]
    g = VGroup()
    for q in range(7):
        P = [(q + a, b) for a, b in H]
        for A, B, C, D in ((P[0], P[1], P[2], P[3]), (P[0], P[3], P[4], P[5])):
            def f(u, v, A=A, B=B, C=C, D=D):
                a = (A[0] * (1 - u) + B[0] * u) * (1 - v) + (D[0] * (1 - u) + C[0] * u) * v
                b = (A[1] * (1 - u) + B[1] * u) * (1 - v) + (D[1] * (1 - u) + C[1] * u) * v
                return sur(a, b)
            g.add(Surface(f, u_range=[0, 1], v_range=[0, 1], lisse=True, resolution=(24, 24), fill_color=SEPT[q], stroke_opacity=0, contour=0))
        for j in range(3):
            A, B = P[j], P[j + 1]
            g.add(ParametricFunction(lambda t, A=A, B=B: sur(A[0] + t * (B[0] - A[0]), A[1] + t * (B[1] - A[1]), 1.012), t_range=[0, 1], color=NUIT, stroke_width=6))
    return g
