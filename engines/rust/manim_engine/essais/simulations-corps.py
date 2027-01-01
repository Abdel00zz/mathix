#! description {Trois corps en huit, galaxie, gaz dans une boîte, nappe qui tombe sur une boule, drapeau}
from manim import *


class Corps(ThreeDScene):
    def construct(self):
        huit = NBody("figure_eight", radius_of_disk=2.4, colors=[RED, BLUE, ORANGE], radius=0.14, trail=1.2)
        self.play(FadeIn(huit), run_time=0.3)
        huit.start(2)
        self.wait(1)
        self.remove(huit)

        self.set_camera_orientation(phi=62 * DEGREES, theta=-55 * DEGREES)
        galaxie = NBody("galaxy", count=500, radius_of_disk=2.6)
        self.add(galaxie)
        galaxie.start(1.5)
        self.begin_ambient_camera_rotation(0.2)
        self.wait(0.6)
        # Arrêter la caméra n'arrête pas les étoiles.
        self.stop_ambient_camera_rotation()
        avant = galaxie.get_time()
        self.wait(0.4)
        assert galaxie.get_time() > avant + 0.5
        self.remove(galaxie)

        gaz = HardGas(150, width=4, height=2.4, depth=2.4, radius=0.09, start="left", sides=[RED, BLUE], gravity=1)
        boite = Prism(dimensions=[4, 2.4, 2.4], fill_opacity=0.05, stroke_width=1.5)
        self.add(boite, gaz)
        gaz.start(1)
        self.wait(0.8)
        self.remove(boite, gaz)

        boule = Sphere(radius=0.9, lisse=True, fill_color=RED)
        nappe = Cloth(width=3.2, height=3.2, resolution=22, orientation="horizontal", pins="none", center=OUT * 1.2, sphere=(ORIGIN, 0.9), floor=-1.2, verso=ORANGE)
        self.add(boule, nappe)
        nappe.start(1)
        self.wait(0.8)
        self.remove(boule, nappe)
        drapeau = Cloth(width=3, height=2, resolution=20, pins="left", wind=[20, 6, 0], grille=(6, 4))
        self.add(drapeau)
        drapeau.start(1)
        self.wait(0.6)
