#! description {Changer le dénominateur.}
class Condition(Scene):
    def construct(self):
        self.next_section(r"Reprenons les vingt couples sans remise. On cherche une rouge au second tirage.")
        T = [[vignette(i,j) for j in range(5)] for i in range(5)]
        self.play(FadeIn(axes_urne()),*[FadeIn(T[i][j]) for i in range(5) for j in range(5) if i!=j],run_time=1.2)
        self.wait(3.6)

        self.next_section(r"On apprend que la première boule est rouge. Quelles lignes faut-il garder ?")
        def ligne(i):
            return segment(cellule(i,-1)+p(-0.51,0.33),cellule(i,-1)+p(-0.51,-0.33),OR,TRAIT)
        g = VGroup(*[ligne(i) for i in range(3)])
        self.play(FadeIn(g,lag_ratio=0.3),run_time=1)
        self.wait(3.9)

        self.next_section(r"Seules trois lignes restent possibles. Elles offrent douze couples, tous de même probabilité.")
        self.play(*[FadeOut(T[i][j]) for i in [3,4] for j in range(5) if i!=j],run_time=1.2)
        self.wait(3.9)

        self.next_section(r"Dans ces lignes, six cases donnent une seconde rouge. La probabilité cherchée vaut $\dfrac6{12}=\dfrac12$.")
        q = VGroup(*[cercle(cellule(i,j)) for i in range(3) for j in range(3) if i!=j])
        self.play(FadeIn(q,lag_ratio=0.16),run_time=1.7)
        self.wait(4.1)

        self.next_section(r"\definition{Sachant $A$, on rapporte l’intersection à $A$. Pour $P(A)>0$, $P_A(B)=\dfrac{P(A\cap B)}{P(A)}$.}")
        self.play(FadeIn(nom(r"\frac{6}{12}",OR,p(0,-1.75),54)),run_time=0.95)
        self.wait(5.4)

        self.next_section(r"\application{Si la première est bleue, six couples sur huit donnent une rouge. La probabilité devient \textbf{$\dfrac34$}.}")
        self.play(*[FadeOut(o) for o in self.mobjects],run_time=0.55)
        self.play(FadeIn(axes_urne()),FadeIn(VGroup(*[vignette(i,j) for i in [3,4] for j in range(5) if i!=j])),run_time=0.8)
        self.play(*[FadeIn(ligne(i)) for i in [3,4]],*[FadeIn(cercle(cellule(i,j))) for i in [3,4] for j in range(3)],run_time=1.2)
        self.wait(3.8)
