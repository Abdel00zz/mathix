from manim import *


class Vecteurs(VectorScene):
    def construct(self):
        self.add_plane()
        base = self.get_basis_vectors()
        self.play(Create(base))
        v = self.add_vector([3, 2])
        self.write_vector_coordinates(v)
        self.label_vector(v, "u")
        self.wait(0.5)
