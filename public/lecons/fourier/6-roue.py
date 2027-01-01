#! description {Une roue filmée accélère, semble tourner à l'envers, puis s'arrêter. Entre deux images, chaque rayon arrive juste avant la place du rayon suivant.}
class Roue(ThreeDScene):
    def construct(self):
        z = 0.62 if HAUT else 1.0
        N, R = 8, 1.9
        vrai = ValueTracker(0.0)

        def roue(a, c=ORIGIN, r=R, marque=False, clair=1.0):
            G = VGroup(Circle(radius=r, color=CIEL, stroke_width=9 * r / R + 1, stroke_opacity=clair).move_to(c), Circle(radius=0.16 * r, color=CIEL, fill_color=NUIT, fill_opacity=1, stroke_width=4, stroke_opacity=clair).move_to(c).couche("devant"))
            for i in range(N):
                m = marque and i == 0
                G.add(Line(polaire(0.16 * r, a + 360 * i / N, c), polaire(r, a + 360 * i / N, c), color=CORAIL if m else IVOIRE, stroke_width=(7 if m else 4.5) * (0.55 + 0.45 * r / R), stroke_opacity=clair))
            return G
        self.set_camera_orientation(phi=0, theta=-90 * D, zoom=1.0 * z)

        # Le film garde 24 images par seconde : entre deux images, la roue affichée ne bouge pas.
        def filme(s):
            n = np.floor(24 * s + 1e-6) / 24
            return 360 / N * 24 * (n * n / 15.2 if n < 7.6 else n - 3.8)  # un rayon par image à 7,6 s
        s = ValueTracker(0.0)
        film = always_redraw(lambda: roue(-filme(s.get_value())))
        self.next_section("Une roue de charrette accélère dans un film. Regardez bien ses rayons.")
        self.play(FadeIn(film), run_time=0.8)
        self.add_sound("glisse 2 8 7")
        self.play(s.animate.set_value(3.8), run_time=3.8, rate_func=linear)
        self.next_section("Soudain, elle semble tourner \\textbf{à l’envers}, puis s’arrêter. Pourquoi ?")
        self.play(s.animate.set_value(9.0), run_time=5.2, rate_func=linear)

        r, pas = 0.98, 2.35
        bande = VGroup(*[VGroup(RoundedRectangle(width=2.22, height=2.5, corner_radius=0.12, color=IVOIRE, stroke_width=2, stroke_opacity=0.5).move_to(p((i - 2) * pas, 0)), roue(90 - 40 * i, p((i - 2) * pas, 0), r, True)) for i in range(5)])
        self.next_section("Une caméra garde $24$ images par seconde. Entre deux images, elle ne voit rien.")
        self.play(FadeOut(film), run_time=0.4)
        for i in range(5):
            self.add_sound("goutte 5")
            self.play(FadeIn(bande[i]), run_time=0.45)
        self.wait(2.0)

        self.next_section("D’une image à la suivante, le rayon rouge avance de $40^\\circ$.")
        g = roue(90, ORIGIN, R, True)
        self.play(FadeOut(bande), FadeIn(g), run_time=0.7)
        arc = Arc(radius=R + 0.32, start_angle=90 * D, angle=-40 * D, color=CORAIL, stroke_width=7)
        q40, q5 = MathTex(r"40^\circ", font_size=44, color=CORAIL).move_to(polaire(R + 0.82, 72)), MathTex(r"5^\circ", font_size=40, color=OR).move_to(polaire(R + 0.72, 46))
        self.add_sound("glisse 3 6 1.6")
        self.play(Rotate(g, -40 * D, axis=OUT, about_point=ORIGIN), Create(arc), FadeIn(q40), run_time=1.6, rate_func=DOUX)
        self.wait(1.4)

        self.next_section(r"\propriete{Les rayons se ressemblent tous. L’œil choisit le \textbf{plus court} chemin : $5^\circ$ en arrière.}")
        cible = Line(polaire(0.3, 45), polaire(R, 45), color=OR, stroke_width=5, stroke_opacity=0.55)
        court = Arc(radius=R + 0.32, start_angle=45 * D, angle=5 * D, color=OR, stroke_width=11)
        self.add_sound("cloche 5")
        self.play(FadeIn(cible), Create(court), FadeIn(q5), run_time=0.9)
        self.move_camera(zoom=1.75 * z, frame_center=polaire(1.75, 60), run_time=1.8, rate_func=DOUX)
        self.wait(1.8)
        self.move_camera(zoom=1.0 * z, frame_center=ORIGIN, run_time=1.2, rate_func=DOUX)

        self.next_section(r"\application{La roue a $8$ rayons. À quelle vitesse semble-t-elle \textbf{immobile} pour la première fois ?}")
        self.play(FadeOut(VGroup(arc, court, cible, q40, q5)), run_time=0.5)
        self.wait(2.4)
        self.next_section(r"\ligne[Il faut]{$\dfrac18$ de tour par image}{Chaque rayon prend alors la place du suivant.}")
        self.add_sound("goutte 3")
        self.play(Rotate(g, -5 * D, axis=OUT, about_point=ORIGIN), run_time=0.8, rate_func=DOUX)
        self.wait(1.4)
        self.next_section(r"\ligne[Or]{le film a $24$ images par seconde}{}")
        self.add_sound("goutte 4")
        self.wait(1.9)
        self.next_section(r"\resultat[Donc]{la vitesse est $\dfrac18\times 24=3$ tours par seconde}{}")
        self.add_sound("accord 3")
        self.wait(2.4)
