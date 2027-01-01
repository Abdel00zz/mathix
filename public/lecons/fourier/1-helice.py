#! description {Un point fait le tour d'un cercle. Il avance en même temps et trace un ressort. Vu de face, le ressort est un cercle ; vu de côté, c'est une onde.}
class Helice(ThreeDScene):
    def construct(self):
        z = 0.62 if HAUT else 1.0
        self.set_camera_orientation(phi=90 * D, theta=0, zoom=1.15 * z, focal_distance=200)
        pas, d = 1.9, 4.2
        f, r, t = ValueTracker(0.5), ValueTracker(1.5), ValueTracker(0.0)  # tours par seconde, rayon, tours déjà faits
        file = ValueTracker(0.0)
        # Le point reste à l'avant ; le fil déjà tracé s'éloigne derrière lui.
        rond = always_redraw(lambda: cercle(ORIGIN, r.get_value(), CIEL, 4, 0.9).rotate(90 * D, axis=UP).shift(RIGHT * d))

        def bout():
            a = TAU * t.get_value()
            return p(d, r.get_value() * np.cos(a), r.get_value() * np.sin(a))
        plume = always_redraw(lambda: Sphere(radius=0.15, resolution=(16, 10), lisse=True, fill_color=CORAIL, stroke_opacity=0).move_to(bout()))
        rayon = always_redraw(lambda: Line(p(d, 0, 0), bout(), color=IVOIRE, stroke_width=4))
        axe = Line(p(-5.2, 0, 0), p(d, 0, 0), color=CIEL, stroke_width=2, stroke_opacity=0.55)

        fil_d_or = always_redraw(lambda: helice(pas, r.get_value(), f.get_value(), t.get_value(), file.get_value() * 4.6, d))

        self.next_section("Un point fait le tour d’un cercle, toujours à la même vitesse.")
        self.add_sound("cloche 3")
        self.play(FadeIn(rond), FadeIn(rayon), FadeIn(plume), run_time=0.8)
        self.add_sound("glisse 2 5 4")
        self.play(t.animate.set_value(1.5), run_time=3.6, rate_func=linear)

        self.next_section("Laissons-le tracer un fil qui s’éloigne pendant qu’il tourne.")
        self.add(axe, fil_d_or)
        self.add_sound("souffle 2")
        self.move_camera(phi=68 * D, theta=-42 * D, zoom=0.92 * z, focal_distance=20, added_anims=[t.animate.set_value(4.0), file.animate.set_value(1.0)], run_time=5, rate_func=linear)

        self.next_section("De côté, on ne voit plus de cercle. Le point monte et descend : c’est une \\textbf{onde}.")
        self.add_sound("glisse 5 2 3")
        self.move_camera(phi=90 * D, theta=-90 * D, zoom=1.0 * z, focal_distance=200, added_anims=[t.animate.set_value(5.5)], run_time=3.4, rate_func=DOUX)
        self.play(t.animate.set_value(6.5), run_time=2.0, rate_func=linear)

        self.next_section(r"\definition{La \textbf{fréquence} est le nombre de tours par seconde.}")
        self.add_sound("glisse 2 7 2")
        self.play(f.animate.set_value(1.0), run_time=1.8, rate_func=DOUX)
        self.play(t.animate.set_value(9.5), run_time=3.0, rate_func=linear)

        self.next_section(r"\propriete{Le rayon du cercle donne la \textbf{hauteur} de l’onde.}")
        self.add_sound("goutte 5")
        self.play(r.animate.set_value(0.7), run_time=1.4, rate_func=DOUX)
        self.add_sound("goutte 2")
        self.play(r.animate.set_value(1.5), run_time=1.4, rate_func=DOUX)
        self.wait(1.4)

        self.next_section("Cercle ou onde : c’est la même courbe, vue de deux côtés.")
        self.add_sound("accord 3")
        self.move_camera(phi=72 * D, theta=-38 * D, zoom=0.92 * z, focal_distance=20, added_anims=[t.animate.set_value(12.5)], run_time=3.6, rate_func=DOUX)
        self.wait(1.0)
