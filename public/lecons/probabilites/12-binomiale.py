#! description {Compter les succès de répétitions indépendantes.}
class Binomiale(Scene):
    def construct(self):
        self.next_section(r"Trois graines germent indépendamment. Chacune a une probabilité $p=0{,}8$ de germer.")
        def germe(a,oui):
            m = VGroup(boule(a,True,0.119))
            if oui:
                m.add(segment(a,a+p(0,0.22),CIEL,CONSTRUIT),plein([a+p(0,0.16),a+p(-0.2,0.19),a+p(-0.27,0.32),a+p(-0.08,0.29)],CIEL),plein([a+p(0,0.16),a+p(0.19,0.19),a+p(0.26,0.35),a+p(0.08,0.29)],CIEL))
            return m
        sol = VGroup(*[segment(p(x-0.76,-0.28),p(x+0.76,-0.28),GRIS,TRAIT) for x in [-2,0,2]])
        self.play(FadeIn(sol),*[FadeIn(germe(p(x,0),False).scale(2.3)) for x in [-2,0,2]],run_time=1)
        self.wait(1.6)
        self.play(*[FadeIn(germe(p(x,0.27),True).scale(2.3)) for x in [-2,2]],run_time=1.3)
        self.wait(1.5)

        self.next_section(r"Chaque graine germe ou non. Les trois épreuves donnent huit chemins.")
        self.play(*[FadeOut(o) for o in self.mobjects],run_time=0.6)
        def noeud(k,i):
            return p(-3.13+1.87*k,(0.5*(2**k-1)-i)*5.76/(2**k))
        self.add(point(noeud(0,0),OR))
        for k in [1,2,3]:
            v = VGroup()
            for i in range(2**k):
                a,b = noeud(k-1,int(i/2)),noeud(k,i)
                v.add(branche(a,b,0.17,0.24,GRIS,GUIDE),germe(b,i%2==0))
            self.play(FadeIn(v,lag_ratio=0.04),run_time=1.1)
        self.wait(1.5)

        self.next_section(r"Deux germinations exactement. Sur quels chemins la graine qui ne germe pas peut-elle se trouver ?")
        for j in [1,2,4]:
            for k in [1,2,3]:
                i = int(j/(2**(3-k)))
                self.play(Create(branche(noeud(k-1,int(i/2)),noeud(k,i),0.17,0.24,OR,TRAIT)),run_time=0.29)
            self.play(FadeIn(point(noeud(3,j)+p(0.68,0),OR)),run_time=0.32)
        self.wait(2.1)

        self.next_section(r"Chacun des trois chemins pèse $p^2(1-p)$. On obtient $3\times0{,}8^2\times0{,}2=0{,}384$.")
        self.play(*[FadeOut(o) for o in self.mobjects],run_time=0.6)
        for i in range(3):
            self.play(*[FadeIn(germe(p((j-1)*1.74,(1-i)*1.61-0.23),i!=j).scale(2.1)) for j in range(3)],run_time=0.8)
        self.wait(3.4)

        self.next_section(r"\definition{Sur $n$ essais indépendants de même probabilité $p$, le nombre de succès suit la loi binomiale $\mathcal B(n,p)$.}")
        for i in range(3):
            self.play(FadeIn(cercle(p((i-1)*1.74,(1-i)*1.61-0.23),0.46)),run_time=0.73)
        self.wait(3.6)

        self.next_section(r"\propriete{$P(X=k)=C_n^k p^k(1-p)^{n-k}$. Le coefficient compte les places des $k$ succès.}")
        self.play(*[FadeOut(o) for o in self.mobjects],run_time=0.65)
        for i in range(3):
            self.play(*[FadeIn(case(p((j-1)*1.36,(1-i)*1.32),1.05,CIEL if i!=j else CORAIL,0.19)) for j in range(3)],*[FadeIn(germe(p((j-1)*1.36,(1-i)*1.32-0.13),i!=j).scale(1.6)) for j in range(3)],run_time=0.81)
        self.wait(3.4)
