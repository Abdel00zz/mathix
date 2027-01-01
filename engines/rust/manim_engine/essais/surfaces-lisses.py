from manim import *


class SurfacesLisses(ThreeDScene):
    """Tout ce qu'une surface lisse sait faire : transparence, lignes, autre côté, déroulé, passage d'une forme à une autre."""

    def construct(self):
        self.set_camera_orientation(phi=68 * DEGREES, theta=-60 * DEGREES)
        boule = Sphere(radius=1.5, lisse=True, grille=(12, 8), fill_color=BLUE, fill_opacity=0.35).shift(3.6 * LEFT)
        equateur = Circle(radius=1.5, color=RED, stroke_width=6).shift(3.6 * LEFT)
        rayon = Line(3.6 * LEFT, 3.6 * LEFT + np.array([1.5 * np.cos(-1.0), 1.5 * np.sin(-1.0), 0]), color=ORANGE, stroke_width=6)
        tore = Torus(major_radius=1.1, minor_radius=0.45, lisse=True, resolution=(48, 24), fill_color=TEAL)
        axe = Line(2 * IN, 2 * OUT, color=GRAY, stroke_width=5)
        drap = Surface(lambda u, v: np.array([u, v, 0.35 * np.sin(2 * u) * np.cos(2 * v)]), u_range=[-1.6, 1.6], v_range=[-1.6, 1.6],
                       lisse=True, resolution=24, grille=(8, 8), fill_color=YELLOW, verso=PURPLE).shift(3.7 * RIGHT)
        tube = Cylinder(radius=0.5, height=1.2, lisse=True, resolution=(4, 40), fill_color=GOLD).shift(3.7 * RIGHT + 1.3 * OUT)
        nom = MathTex("r").move_to(rayon.get_center() + 0.35 * OUT).fix_orientation()
        self.add(boule, equateur, rayon, tore, axe, drap, tube, nom)
        self.wait(0.4)
        self.play(FadeOut(boule), run_time=0.5)
        self.play(Create(boule), Rotate(tore, PI / 3, axis=RIGHT), run_time=1.5)
        self.play(Transform(tore, Sphere(radius=1.2, lisse=True, resolution=(48, 24), fill_color=TEAL)), run_time=1)
        self.move_camera(theta=-20 * DEGREES, run_time=1)
        self.wait(0.3)
