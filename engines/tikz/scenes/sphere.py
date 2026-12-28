from manim import *


class SphereEtPlan(ThreeDScene):
    """Le plan descend : il manque la sphère, la touche, puis la coupe suivant un cercle."""

    def construct(self):
        R = 2
        self.set_camera_orientation(phi=72 * DEGREES, theta=-50 * DEGREES, zoom=0.85)
        d = ValueTracker(2.9)
        rayon = lambda: np.sqrt(max(0, R**2 - d.get_value() ** 2))

        sphere = Sphere(radius=R, resolution=(24, 48), checkerboard_colors=[BLUE_D, BLUE_E], fill_opacity=0.28)
        centre = Dot3D(ORIGIN, radius=0.06, color=WHITE)
        omega = MathTex(r"\Omega").move_to([-0.3, 0, -0.25])
        plan = always_redraw(lambda: Square(side_length=6, color=TEAL, fill_opacity=0.18, stroke_width=2).move_to([0, 0, d.get_value()]))
        nom = always_redraw(lambda: MathTex("(P)", color=TEAL).move_to([2.6, -2.5, d.get_value() + 0.3]))
        distance = always_redraw(lambda: Line(ORIGIN, [0, 0, d.get_value()], color=BLUE, stroke_width=6))
        lettre = always_redraw(lambda: MathTex("d", color=BLUE).move_to([-0.3, 0, d.get_value() / 2]))
        self.add_fixed_orientation_mobjects(omega, nom, lettre)

        lecture = VGroup(MathTex("R = 2"), VGroup(MathTex("d ="), DecimalNumber(2.9, num_decimal_places=2, color=BLUE)).arrange(RIGHT, buff=0.15)).arrange(DOWN, aligned_edge=LEFT).to_corner(UL)
        lecture[1][1].add_updater(lambda m: m.set_value(d.get_value()))
        self.add_fixed_in_frame_mobjects(lecture)

        self.next_section("La distance d dépasse le rayon R : aucun point commun.")
        self.play(FadeIn(sphere), FadeIn(centre, omega), run_time=1.2)
        self.play(FadeIn(plan, nom), Create(distance), FadeIn(lettre), FadeIn(lecture))
        cas = MathTex(r"d > R", r"\;:\;", r"(P)\cap(S)=\varnothing").to_corner(UR)
        self.add_fixed_in_frame_mobjects(cas)
        self.play(Write(cas))
        self.wait(0.5)

        self.next_section("Pour d = R, le plan est tangent à la sphère en H.")
        self.play(d.animate.set_value(2), run_time=2.2)
        h = Dot3D([0, 0, 2], radius=0.08, color=RED)
        nom_h = MathTex("H", color=RED).move_to([0.3, 0, 2.35])
        self.add_fixed_orientation_mobjects(nom_h)
        cas2 = MathTex(r"d = R", r"\;:\;", r"(P)\cap(S)=\{H\}").to_corner(UR)
        self.add_fixed_in_frame_mobjects(cas2)
        self.play(GrowFromCenter(h), FadeIn(nom_h), FadeOut(cas, shift=0.3 * UP), FadeIn(cas2, shift=0.3 * UP))
        self.play(Flash(h, color=RED))
        self.wait(0.5)

        self.next_section("Pour d < R, la section est un cercle de centre H.")
        h.add_updater(lambda m: m.move_to([0, 0, d.get_value()]))
        nom_h.add_updater(lambda m: m.move_to([0.15, 0.15, d.get_value() + 0.3]))
        cercle = always_redraw(lambda: Circle(radius=max(rayon(), 0.001), color=ORANGE, stroke_width=7, fill_opacity=0.25).move_to([0, 0, d.get_value()]))
        cas3 = MathTex(r"d < R", r"\;:\;", r"(P)\cap(S)=\mathcal{C}(H, r)").to_corner(UR)
        self.add_fixed_in_frame_mobjects(cas3)
        self.add(cercle)
        self.play(d.animate.set_value(1.2), Succession(AnimationGroup(FadeOut(cas2, shift=0.3 * UP), FadeIn(cas3, shift=0.3 * UP)), Wait(1.5)), run_time=3)
        self.move_camera(phi=62 * DEGREES, theta=-20 * DEGREES, run_time=2.5)

        self.next_section("Le triangle ΩHM est rectangle en H : Pythagore donne r.")
        u = np.array([np.cos(0.95), np.sin(0.95), 0])
        m = 1.6 * u + 1.2 * OUT
        rayon_c = Line([0, 0, 1.2], m, color=ORANGE, stroke_width=6)
        grand = Line(ORIGIN, m, color=WHITE, stroke_width=5)
        noms = VGroup(MathTex("r", color=ORANGE).move_to(0.85 * u + 1.45 * OUT), MathTex("R").move_to(1.0 * u + 0.4 * OUT), MathTex("M").move_to(1.95 * u + 1.2 * OUT))
        self.add_fixed_orientation_mobjects(*noms)
        self.play(Create(rayon_c), Create(grand), FadeIn(noms), FadeIn(Dot3D(m, radius=0.07, color=ORANGE)))
        formule = MathTex("r", "=", r"\sqrt{R^2-d^2}", "=", r"\sqrt{4-1{,}44}", "=", "1{,}6").to_edge(DOWN)
        formule.set_color_by_tex("r", ORANGE)
        self.add_fixed_in_frame_mobjects(formule)
        self.play(Write(formule), run_time=2)
        self.wait()
