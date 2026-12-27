//! Issues équiprobables d'un tirage. Les objets sont numérotés de 1 à n.
//! On garde le dénominateur de l'expérience même en filtrant les issues montrées.

#[derive(Clone, Copy, PartialEq)]
enum Mode { Remise, Successif, Simultane }

struct Tirage {
    n: usize,
    k: usize,
    mode: Mode,
    somme: usize,
    premier: usize,
    // Nombre de valeurs de 1 à seuil. La valeur k+1 désactive le filtre.
    seuil: usize,
    compte: usize,
}

impl Tirage {
    // Un masque des objets déjà tirés évite les permutations inutiles.
    // On coupe une branche dès que la somme ou l'effectif devient impossible.
    fn visite(&self, chemin: &mut [usize; 8], i: usize, libres: u32, total: usize, succes: usize, out: &mut Vec<f64>) -> Option<()> {
        let reste = self.k - i;
        if (self.somme > 0 && !(total + reste..=total + reste * self.n).contains(&self.somme))
            || (self.compte <= self.k && !(succes..=succes + reste).contains(&self.compte)) {
            return Some(());
        }
        if i == self.k {
            if out.len() >= 1 + 64 * self.k { return None; }
            out.extend(chemin[..i].iter().map(|&x| x as f64));
            return Some(());
        }
        let mut possibles = if i == 0 && self.premier > 0 {
            1 << (self.premier - 1)
        } else {
            libres
        };
        while possibles != 0 {
            let x = possibles.trailing_zeros() as usize + 1;
            possibles &= possibles - 1;
            let suite = match self.mode {
                Mode::Remise => libres,
                Mode::Successif => libres & !(1 << (x - 1)),
                Mode::Simultane => possibles,
            };
            chemin[i] = x;
            self.visite(chemin, i + 1, suite, total + x, succes + usize::from(x <= self.seuil), out)?;
        }
        Some(())
    }
}

/// [n, k, mode, somme ou 0, seuil, compte ou -1, premier facultatif] → [cardinal, ...issues].
/// Les bornes sont vérifiées ici aussi, l'ABI peut être appelée sans l'éditeur.
pub fn issues(q: &[f64]) -> Option<Vec<f64>> {
    let (parametres, premier) = match q.len() {
        6 => (q, 0.),
        7 => (&q[..6], q[6]),
        _ => return None,
    };
    let &[n, k, mode, somme, seuil, compte] = parametres else { return None };
    if !q.iter().all(|x| x.is_finite() && x.fract() == 0.)
        || !(1.0..=32.).contains(&n) || !(1.0..=8.).contains(&k)
        || !(0.0..=n).contains(&premier) || (mode == 2. && premier != 0.)
        || !(0.0..=n*k).contains(&somme) || !(0.0..=n).contains(&seuil)
        || !(-1.0..=k).contains(&compte) || n.powi(k as i32) > 1_000_000. {
        return None;
    }
    let mode = match mode {
        0. => Mode::Remise,
        1. if k <= n => Mode::Successif,
        2. if k <= n => Mode::Simultane,
        _ => return None,
    };
    let (n,k) = (n as usize,k as usize);
    let t = Tirage {
        n, k, mode,
        somme: somme as usize,
        premier: premier as usize,
        seuil: seuil as usize,
        compte: if compte < 0. { k + 1 } else { compte as usize },
    };
    let mut card = 1;
    for i in 0..k {
        card *= if mode == Mode::Remise { n } else { n-i };
        if mode == Mode::Simultane { card /= i+1; }
    }
    let mut out = vec![card as f64];
    t.visite(&mut [0;8], 0, u32::MAX >> (32-n), 0, 0, &mut out)?;
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn premiere_boule_connue() {
        let avec = issues(&[4., 2., 0., 0., 2., -1., 1.]).unwrap();
        let sans = issues(&[4., 2., 1., 0., 2., -1., 1.]).unwrap();
        assert_eq!(avec, [16., 1., 1., 1., 2., 1., 3., 1., 4.]);
        assert_eq!(sans, [12., 1., 2., 1., 3., 1., 4.]);
        assert!(issues(&[4., 2., 2., 0., 2., -1., 1.]).is_none());
    }

    #[test]
    fn couleurs_et_sommes() {
        let vertes = issues(&[6.,2.,2.,0.,4.,2.]).unwrap();
        assert_eq!(vertes, [15.,1.,2.,1.,3.,1.,4.,2.,3.,2.,4.,3.,4.]);
        let sept = issues(&[6.,2.,0.,7.,0.,-1.]).unwrap();
        assert_eq!(sept, [36.,1.,6.,2.,5.,3.,4.,4.,3.,5.,2.,6.,1.]);
        let piles = issues(&[2.,4.,0.,0.,1.,2.]).unwrap();
        assert_eq!((piles[0],piles.len()),(16.,25));
        for (mode,card) in [(0.,16),(1.,12),(2.,6)] {
            let v = issues(&[4.,2.,mode,0.,0.,-1.]).unwrap();
            assert_eq!((v[0],v.len()),(card as f64,1+card*2));
        }
    }
    #[test]
    fn bornes_et_issues_impossibles() {
        assert_eq!(issues(&[6.,2.,2.,2.,0.,-1.]).unwrap(), [15.]);
        for mauvaise in [[2.,3.,1.,0.,0.,-1.],[32.,8.,0.,0.,0.,-1.],[3.1,2.,0.,0.,0.,-1.],[6.,3.,0.,0.,0.,-1.]] {
            assert!(issues(&mauvaise).is_none());
        }
    }
}
