#! description {Passer des couples aux poignées.}
class Combinaisons(Scene):
    def construct(self):
        self.next_section(r"Cette fois, on prend deux boules ensemble. Laquelle est sortie la première ?")
        self.play(FadeIn(axes_urne()),run_time=0.65)
        H = [vignette(i,j) for i in range(5) for j in range(i+1,5)]
        B = [vignette(j,i) for i in range(5) for j in range(i+1,5)]
        self.play(*[FadeIn(o) for o in H+B],run_time=1.3)
        self.wait(3)

        self.next_section(r"Les cases $(2,4)$ et $(4,2)$ désignent la même poignée.")
        marques = VGroup(cercle(cellule(1,3)),cercle(cellule(3,1)))
        self.play(FadeIn(marques),run_time=0.7)
        self.wait(4)

        self.next_section(r"Replions le tableau. Les vingt couples se superposent deux à deux. Il reste dix poignées.")
        self.play(FadeOut(marques),Create(tirets(cellule(0,0)-p(0.3,-0.3),cellule(4,4)+p(0.3,-0.3),OR)),run_time=0.75)
        self.play(*[B[i].animate.move_to(H[i].get_center()) for i in range(10)],run_time=2,rate_func=DOUX)
        self.play(*[FadeOut(o) for o in B],run_time=0.6)
        self.wait(2.4)

        self.next_section(r"Avec trois boules distinctes, la même poignée donne $3\times2\times1=6$ ordres.")
        self.play(*[FadeOut(o) for o in self.mobjects],run_time=0.6)
        ordres = [(1,2,4),(1,4,2),(2,1,4),(2,4,1),(4,1,2),(4,2,1)]
        triples = []
        for i in range(6):
            a = p(-1.67+3.34*(i%2),1.77-1.77*int(i/2))
            triples.append(VGroup(*[boule(a+p((j-1)*0.86,0),n<4,0.395,n) for j,n in enumerate(ordres[i])]))
            self.play(FadeIn(triples[i]),run_time=0.48)
        self.wait(2.1)

        self.next_section(r"\definition{Le nombre d’ordres de $p$ objets distincts est $p!=p(p-1)\cdots1$. Par convention, $0!=1$.}")
        self.play(*[FadeIn(segment(t.get_center()+p(-1.18,-0.56),t.get_center()+p(1.18,-0.56),OR,CONSTRUIT)) for t in triples],run_time=1)
        self.wait(4.7)

        self.next_section(r"\propriete{Pour choisir $p$ objets parmi $n$ sans ordre, on divise par $p!$. Ainsi $C_n^p=\dfrac{A_n^p}{p!}$.}")
        self.play(*[FadeOut(o) for o in self.mobjects],run_time=0.7)
        self.play(FadeIn(urne(p(0,-1.35),3.65,2.6)),run_time=0.6)
        self.play(FadeIn(VGroup(*[boule(p((j-1)*1.04,-0.72),j<2,0.49,n) for j,n in enumerate([1,2,4])]),lag_ratio=0.18),run_time=1.3)
        self.wait(3.5)
