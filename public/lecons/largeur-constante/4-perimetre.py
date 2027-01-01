#! description {Les trois arcs du triangle de Reuleaux se rangent côte à côte et forment un demi-cercle de rayon a. Le périmètre vaut donc pi fois a, comme pour le disque de même largeur.}
class Perimetre(Scene):
    def construct(self):
        a = 3.1 if not HAUT else 2.9
        c = p(0, -0.2)
        S = sommets(a, 3, c)
        Q = p(0, -1.3)
        t = ValueTracker(0)

        def arc(k):
            """L'arc centré au sommet k glisse vers le demi-cercle : son centre rejoint Q, puis il tourne autour de lui."""
            s = np.clip(t.get_value() - 0.12 * k, 0, 1)
            debut = PI / 2 + k * TAU / 3 + PI - PI / 6
            fin = k * PI / 3
            tour = (fin - debut + PI) % TAU - PI
            o = S[k] + s * (Q - S[k])
            d = debut + s * tour
            # Les extrémités dorées distinguent les trois arcs sans masquer leur continuité.
            g = VGroup(Arc(radius=a, start_angle=d, angle=PI / 3, arc_center=o, color=CIEL, stroke_width=CONTOUR))
            for extremite in (o + a * vers(d), o + a * vers(d + PI / 3)):
                g.add(Line(o, extremite, color=GRIS, stroke_width=2.2, stroke_opacity=0.65).couche("axes"))
                g.add(Dot(extremite, radius=0.065, color=OR).couche("point"))
            return g

        self.next_section(r"Le contour est fait de trois arcs de $60^\circ$, tous de rayon $a$.")
        arcs = VGroup(*[always_redraw(lambda k=k: arc(k)) for k in range(3)])
        for k in range(3):
            self.add_sound("cloche " + str(3 + k))
            self.play(FadeIn(arcs[k]), run_time=0.6)
        self.wait(1.6)

        self.next_section("Rangeons-les côte à côte. Ils forment un demi-cercle de rayon $a$.")
        self.add_sound("glisse 2 6 3")
        self.play(t.animate.set_value(1.24), run_time=3.2, rate_func=DOUX)
        base = Line(Q - p(a, 0), Q + p(a, 0), color=IVOIRE, stroke_width=APPUI)
        mesure = DoubleArrow(Q + p(0, -0.35), Q + p(a, -0.35), buff=0, color=OR, stroke_width=MESURE, tip_length=0.19)
        self.play(FadeIn(base, mesure, lettre("a", 51, OR, Q + p(a / 2, -0.8))), run_time=0.6)
        self.wait(1.0)

        self.next_section(r"\application{Un triangle de Reuleaux a pour largeur $a$. Calculons son périmètre.}")
        self.wait(3.0)

        self.next_section(r"\ligne{P=3\times\dfrac{1}{6}\times 2\pi a}{Trois arcs. Chacun est un sixième de cercle.}")
        self.add_sound("goutte 3")
        self.wait(3.2)

        self.next_section(r"\ligne{=\dfrac{1}{2}\times 2\pi a}{Trois sixièmes, c’est un demi.}")
        self.add_sound("goutte 4")
        self.wait(2.6)

        self.next_section(r"\resultat{=\pi a}{}")
        self.add_sound("accord 4")
        self.wait(2.8)

        self.next_section(r"\propriete{Toutes les figures de largeur constante $a$ ont le même périmètre : \textbf{$\pi a$}. On l’admet.}")
        w = 2.5 if not HAUT else 2.0
        x = [-3.3, 0, 3.3] if not HAUT else [-2.5, 0, 2.5]
        trois = VGroup(figure(w, CIEL, 0, p(x[0], 0)), figure(w, CIEL, 3, p(x[1], -0.1)), figure(w, CIEL, 7, p(x[2], 0)))
        self.play(FadeOut(*self.mobjects), run_time=0.5)
        self.play(LaggedStart(*[Create(f) for f in trois], lag_ratio=0.25), run_time=1.6)
        self.play(Rotate(trois[0], PI / 2), Rotate(trois[1], PI / 2, about_point=p(x[1], -0.1)), Rotate(trois[2], PI / 2), run_time=3.4, rate_func=DOUX)

        self.next_section("Mais leurs aires diffèrent. À largeur égale, le disque a la plus grande.")
        self.play(FadeOut(trois[2]), trois[0].animate.move_to(p(0, 0)).scale(1.35).set_color(OR), trois[1].animate.shift(p(0, 0.1)).scale(1.35, about_point=p(0, 0)), run_time=1.4, rate_func=DOUX)
        self.wait(2.8)
