#! description {Reconnaître les issues équiprobables.}
class Evenement(Scene):
    def construct(self):
        self.next_section(r"Deux dés équilibrés, lancés indépendamment, donnent chacun un nombre de un à six.")
        des = VGroup(de(p(-1,0),3,1.48,OR),de(p(1,0),4,1.48,VIOLET))
        self.play(FadeIn(des,lag_ratio=0.32),run_time=1)
        self.wait(3.6)

        self.next_section(r"\definition{Chaque couple est une issue. L’univers $\Omega$ rassemble les $36$ issues possibles.}")
        axes = grille_des()
        T = [[case(place_de(i,j),0.68,GRIS,0.51) for j in range(6)] for i in range(6)]
        self.play(FadeOut(des),FadeIn(axes),run_time=1)
        for i in range(6):
            self.play(*[FadeIn(o) for o in T[i]],run_time=0.34)
        self.wait(2.1)

        self.next_section(r"\definition{Un événement est un ensemble d’issues. Six couples donnent la somme $7$.}")
        for i in range(6):
            self.play(T[i][5-i].animate.set_fill(OR,1),run_time=0.35)
        self.wait(2.9)

        self.next_section(r"Regroupons les couples par somme. Le $2$ ne reçoit qu’un couple, le $7$ en reçoit six.")
        self.play(FadeOut(axes),run_time=0.55)
        def ici(i,j):
            return p((i+j-5)*0.627,-1.75+0.58*min(i,5-j))
        self.play(*[T[i][j].animate.scale(0.77).move_to(ici(i,j)) for i in range(6) for j in range(6)],run_time=2.6,rate_func=DOUX)
        self.play(FadeIn(VGroup(*[nom(str(i+2),IVOIRE,p((i-5)*0.627,-2.39),PETIT) for i in range(11)])),run_time=0.65)
        self.wait(2)

        self.next_section(r"\attention{Les onze sommes ne sont pas équiprobables. Les trente-six couples, eux, le sont.}")
        self.play(T[0][0].animate.set_fill(CIEL,1),FadeIn(nom("1",CIEL,p(-3.135,-1.1))),FadeIn(nom("6",OR,p(0,1.86))),run_time=0.8)
        self.wait(4.4)

        self.next_section(r"\propriete{En cas d’équiprobabilité, $P(A)=\dfrac{\operatorname{Card}(A)}{\operatorname{Card}(\Omega)}$. Ici, $P(S=7)=\dfrac6{36}$.}")
        self.play(FadeIn(nom(r"\frac{6}{36}",OR,p(0,2.66),39)),run_time=0.85)
        self.wait(5.2)
