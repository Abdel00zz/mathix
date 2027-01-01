#! description {Ondes par deux fentes, chaleur en relief, motifs, onde quantique, sillage d'un cylindre}
from manim import *


class Champs(ThreeDScene):
    def construct(self):
        fentes = lambda x, y: abs(x) < 0.06 and not (0.3 < abs(y) < 0.55)
        ondes = WaveField(width=5, height=3, resolution=100, sources="left", frequency=2, speed=1.6, walls=fentes)
        self.play(FadeIn(ondes), run_time=0.4)
        ondes.start(1)
        self.wait(1)
        # Un mouvement ne suspend pas l'horloge de la simulation.
        self.play(ondes.animate.scale(0.6).to_edge(LEFT), run_time=0.6)
        assert abs(ondes.get_time() - 1.6) < 0.05
        ondes.stop()
        motifs = ReactionField(width=4, height=3, resolution=80, rate=600).to_edge(RIGHT)
        self.add(motifs.set_time(1))
        self.play(motifs.animate.run(1), run_time=0.5)
        self.play(FadeOut(ondes), FadeOut(motifs), run_time=0.3)

        c = Circle(radius=0.3, color=GRAY, fill_opacity=1).shift(LEFT * 1.4)
        sillage = FluidField(c, width=6, height=3, resolution=90, reynolds=60, speed=3)
        onde = QuantumField(center=[-1, 0, 0], momentum=[5, 0, 0], width=6, height=3, resolution=90, walls=lambda x, y: abs(x - 1) < 0.06 and abs(y) > 0.3, show="phase")
        self.add(sillage, c)
        sillage.start(1)
        self.wait(0.6)
        self.remove(sillage, c)
        self.add(onde)
        onde.start(0.3)
        self.wait(0.6)
        self.remove(onde)

        self.set_camera_orientation(phi=58 * DEGREES, theta=-60 * DEGREES)
        chaleur = HeatField(Circle(radius=0.8), width=6, height=4, resolution=60, diffusivity=0.15, relief=1.4, grille=(12, 8))
        self.add(chaleur)
        chaleur.start(1)
        self.wait(0.8)
