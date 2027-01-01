#! description {Repérer les répétitions dans le tableau.}
class Arrangements(Scene):
    def construct(self):
        self.next_section(r"Une ligne indique le premier numéro. Une colonne indique le second.")
        self.play(FadeIn(axes_urne(),lag_ratio=0.08),run_time=1.4)
        T = [[vignette(i,j) for j in range(5)] for i in range(5)]
        for i in range(5):
            self.play(*[FadeIn(t) for t in T[i]],run_time=0.45)
        self.wait(1.4)

        self.next_section(r"Avec remise, le $2$ peut ressortir. La case $(2,2)$ est possible.")
        q = cercle(cellule(1,1))
        self.play(FadeIn(q),run_time=0.65)
        self.wait(4)

        self.next_section(r"\definition{Les arrangements avec répétition de $p$ éléments parmi $n$ sont au nombre de $n^p$. Ici, $5^2=25$.}")
        self.play(*[FadeIn(cercle(cellule(i,i))) for i in [0,2,3,4]],run_time=1)
        self.wait(4.8)

        self.next_section(r"Sans remise, les cinq cases de la diagonale disparaissent. Il reste $20$ couples.")
        self.play(*[FadeOut(T[i][i]) for i in range(5)],run_time=1.2)
        self.play(*[FadeOut(o) for o in self.mobjects],run_time=0.5)
        self.add(axes_urne(),*[vignette(i,j) for i in range(5) for j in range(5) if i != j])
        self.wait(3.8)

        self.next_section(r"\propriete{Sans répétition, $A_n^p=n(n-1)\cdots(n-p+1)=\dfrac{n!}{(n-p)!}$.}")
        self.play(*[FadeIn(cercle(cellule(0,j))) for j in range(1,5)],run_time=1.3)
        self.wait(4.7)

        self.next_section(r"\application{Un podium parmi huit coureurs offre $8\times7\times6=$ \textbf{$336$} classements.}")
        self.play(*[FadeOut(o) for o in self.mobjects],run_time=0.5)
        rangs = [p(0,1.9),p(-1.82,1.45),p(1.82,1)]
        places = VGroup()
        for i in range(3):
            pos = rangs[i]
            places.add(barre(p(pos[0],-0.8),1.72,pos[1]+0.3,GRIS,0.28),nom(str(i+1),IVOIRE,p(pos[0],pos[1]-0.98),42))
        candidats = [boule(p((i-3.5)*0.82,-2),i<4,0.31,i+1) for i in range(8)]
        self.play(FadeIn(places),*[FadeIn(o) for o in candidats],run_time=0.9)
        for i in range(3):
            self.play(candidats[[4,2,7][i]].animate.move_to(rangs[i]),run_time=0.98,rate_func=DOUX)
        self.wait(2.2)
