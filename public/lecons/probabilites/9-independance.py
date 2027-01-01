#! description {Comparer avant et après une information.}
class Independance(Scene):
    def construct(self):
        self.next_section(r"Sans remise, la chance d’obtenir une rouge au second tirage dépend de la première couleur.")
        def bandes(f,g):
            V = VGroup()
            for x,l,h in [(-1.06,3.12,f),(1.6,2.02,g)]:
                V.add(barre(p(x,-1.8),l,4*h,CORAIL,0.86),barre(p(x,-1.8+4*h),l,4*(1-h),CIEL,0.85))
            return V
        A = bandes(0.5,0.75)
        self.play(FadeIn(A),FadeIn(boule(p(-1.06,-2.4))),FadeIn(boule(p(1.6,-2.4),False)),run_time=1)
        L = VGroup(nom(r"\frac24",IVOIRE,p(-1.06,-0.79),45),nom(r"\frac34",IVOIRE,p(1.6,-0.79),45))
        self.play(FadeIn(L),run_time=0.7)
        self.wait(3.3)

        self.next_section(r"Remettons la boule et mélangeons. Après chaque couleur, la chance d’une rouge redevient $\dfrac35$.")
        self.play(FadeOut(L),Transform(A,bandes(0.6,0.6)),run_time=1.7,rate_func=DOUX)
        self.play(*[FadeIn(nom(r"\frac35",IVOIRE,p(x,-0.79),45)) for x in [-1.06,1.6]],run_time=0.7)
        self.wait(3)

        self.next_section(r"\definition{Deux événements sont indépendants si $P(A\cap B)=P(A)P(B)$. Pour $P(A)>0$, cela équivaut à $P_A(B)=P(B)$.}")
        self.play(Create(tirets(p(-3.04,0.6),p(3.04,0.6),OR,TRAIT)),run_time=1.2)
        self.wait(5.2)

        self.next_section(r"Deux épreuves sont indépendantes si connaître le résultat de l’une ne change pas la loi de l’autre.")
        self.play(*[FadeOut(o) for o in self.mobjects],run_time=0.7)
        self.play(FadeIn(piece(p(-1,0))),FadeIn(piece(p(1,0),False)),run_time=0.9)
        self.wait(3.9)

        self.next_section(r"Une pièce équilibrée vient de donner trois piles. La lance-t-on autrement la quatrième fois ?")
        self.play(*[FadeOut(o) for o in self.mobjects],run_time=0.6)
        for i in range(3):
            self.play(FadeIn(piece(p((i-1.5)*1.55,1))),run_time=0.7)
        self.play(FadeIn(nom("?",IVOIRE,p(2.33,1),57)),run_time=0.55)
        self.wait(2)

        self.next_section(r"\attention{Si les lancers sont indépendants, face garde une chance sur deux. La pièce ne compense rien.}")
        self.play(FadeIn(piece(p(-1,-1.1))),FadeIn(piece(p(1,-1.1),False)),run_time=1)
        self.play(*[FadeIn(nom(r"\frac12",IVOIRE,p(x,-2.28),39)) for x in [-1,1]],run_time=0.9)
        self.wait(3.4)
