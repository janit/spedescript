#ifndef SPEDESCRIPTLIB_HPP
#define SPEDESCRIPTLIB_HPP

#include <cstddef>
#include <cstdlib>
#include <iostream>
#include <random>
#include <string>
#include <unordered_map>

namespace spede {

typedef long long luku;
typedef unsigned long long etumerkiton;

struct teksti {
    std::string s;
    teksti() {}
    teksti(const char* c) : s(c) {}
    teksti(const std::string& c) : s(c) {}
    teksti(std::nullptr_t) = delete;
};

[[noreturn]] inline void voe_rahma_() {
    std::cout << "Voe rähmä" << std::endl;
    std::exit(1);
}

inline void tokasta_(luku x) { std::cout << x; }
inline void tokasta_(const teksti& x) { std::cout << x.s; }
inline void helvata_(luku x) { std::cout << x << '\n'; }
inline void helvata_(const teksti& x) { std::cout << x.s << '\n'; }

inline bool tosi(luku x) { return x != 0; }

typedef std::unordered_map<luku, luku> muisti_t;

inline muisti_t& muisti() {
    static muisti_t m;
    return m;
}

inline muisti_t& kadonnut_muisti() {
    static muisti_t m;
    return m;
}

inline luku& muistaakseni(luku i) { return muisti()[i]; }

inline void menettaa_muistinsa_() {
    kadonnut_muisti() = muisti();
    muisti().clear();
}

inline void muisti_palailee_patkittain_() {
    for (const auto& patka : kadonnut_muisti()) {
        luku& nykyinen = muisti()[patka.first];
        if (nykyinen == 0) nykyinen = patka.second;
    }
    kadonnut_muisti().clear();
}

[[noreturn]] inline void hapy_endko_() {
    std::cout.flush();
    std::exit(0);
}

inline teksti kuulemma() {
    std::string rivi;
    std::getline(std::cin, rivi);
    return rivi;
}

inline luku ynnee(luku a, luku b) { return (luku)((etumerkiton)a + (etumerkiton)b); }
inline teksti ynnee(const teksti& a, const teksti& b) { return a.s + b.s; }
inline teksti ynnee(const teksti& a, luku b) { return a.s + std::to_string(b); }
inline teksti ynnee(luku a, const teksti& b) { return std::to_string(a) + b.s; }

inline luku vahentee(luku a, luku b) { return (luku)((etumerkiton)a - (etumerkiton)b); }
inline luku kertoo(luku a, luku b) { return (luku)((etumerkiton)a * (etumerkiton)b); }

inline luku jakkaa(luku a, luku b) {
    if (b == 0) voe_rahma_();
    if (b == -1) return vahentee(0, a);
    return a / b;
}

inline luku jiannos(luku a, luku b) {
    if (b == 0) voe_rahma_();
    if (b == -1) return 0;
    return a % b;
}

inline luku lottovoittaja(luku arpoja) {
    static std::mt19937_64 kone{std::random_device{}()};
    if (arpoja <= 0) voe_rahma_();
    return (luku)(kone() % (etumerkiton)arpoja);
}

inline luku tupla_uuno(luku a) { return kertoo(a, 2); }
inline teksti tupla_uuno(const teksti& a) { return a.s + a.s; }

inline luku sama_se(luku a, luku b) { return a == b; }
inline luku sama_se(const teksti& a, const teksti& b) { return a.s == b.s; }
inline luku vahemman(luku a, luku b) { return a < b; }
inline luku vahemman(const teksti& a, const teksti& b) { return a.s < b.s; }

inline luku ei_oo(luku a) { return a == 0; }
inline luku seka(luku a, luku b) { return a != 0 && b != 0; }
inline luku tahi(luku a, luku b) { return a != 0 || b != 0; }

inline bool jatkotavu(unsigned char c) { return (c & 0xC0) == 0x80; }

inline luku pituus(const teksti& t) {
    luku n = 0;
    for (unsigned char c : t.s) {
        if (!jatkotavu(c)) ++n;
    }
    return n;
}

inline teksti pala(const teksti& t, luku alku, luku maara) {
    if (alku < 0) alku = 0;
    std::string tulos;
    luku i = -1;
    for (unsigned char c : t.s) {
        if (!jatkotavu(c)) ++i;
        if (i >= alku) {
            if (i - alku >= maara) break;
            tulos += (char)c;
        }
    }
    return tulos;
}

inline luku koodi(const teksti& t) {
    if (t.s.empty()) return 0;
    unsigned char eka = (unsigned char)t.s[0];
    int jatkoja = eka >= 0xF0 ? 3 : eka >= 0xE0 ? 2 : eka >= 0xC0 ? 1 : 0;
    luku k = jatkoja == 0 ? eka : (eka & (0x3F >> jatkoja));
    for (int i = 1; i <= jatkoja && (std::size_t)i < t.s.size(); ++i) {
        k = (k << 6) | ((unsigned char)t.s[i] & 0x3F);
    }
    return k;
}

inline teksti merkki(luku k) {
    std::string s;
    if (k < 0 || k > 0x10FFFF || (k >= 0xD800 && k <= 0xDFFF)) return s;
    if (k < 0x80) {
        s += (char)k;
    } else if (k < 0x800) {
        s += (char)(0xC0 | (k >> 6));
        s += (char)(0x80 | (k & 0x3F));
    } else if (k < 0x10000) {
        s += (char)(0xE0 | (k >> 12));
        s += (char)(0x80 | ((k >> 6) & 0x3F));
        s += (char)(0x80 | (k & 0x3F));
    } else {
        s += (char)(0xF0 | (k >> 18));
        s += (char)(0x80 | ((k >> 12) & 0x3F));
        s += (char)(0x80 | ((k >> 6) & 0x3F));
        s += (char)(0x80 | (k & 0x3F));
    }
    return s;
}

inline luku luvuksi(const teksti& t) {
    const std::string& s = t.s;
    std::size_t alku = 0, loppu = s.size();
    auto tyhjaa = [](char c) { return c == ' ' || c == '\t' || c == '\r' || c == '\n'; };
    while (alku < loppu && tyhjaa(s[alku])) ++alku;
    while (loppu > alku && tyhjaa(s[loppu - 1])) --loppu;
    bool miinus = alku < loppu && s[alku] == '-';
    if (miinus) ++alku;
    if (alku == loppu) return 0;
    etumerkiton n = 0;
    for (std::size_t i = alku; i < loppu; ++i) {
        if (s[i] < '0' || s[i] > '9') return 0;
        etumerkiton numero = (etumerkiton)(s[i] - '0');
        if (n > (9223372036854775807ULL - numero) / 10) return 0;
        n = n * 10 + numero;
    }
    return miinus ? -(luku)n : (luku)n;
}

}

#define suattaapi spede::teksti
#define suottaapi spede::luku
#define olla spede_ei_mittaan = 0; void spede_olla(); int main() { spede_olla(); return 0; } void spede_olla() {
#define olla_vuan(x) = x;
#define nimittain(x) switch (x) {
#define suattaapi_olla_etta(x) case x:
#define vuan_suattaapi_olla default:
#define aina_vuan(x) while (spede::tosi(x)) {
#define eheheh }
#define helvata(x) spede::helvata_(x); break;
#define tokasta(x) spede::tokasta_(x);
#define antaa_olla break;
#define voe_rahma spede::voe_rahma_();
#define hapy_endko spede::hapy_endko_();
#define menettaa_muistinsa spede::menettaa_muistinsa_();
#define muisti_palailee_patkittain spede::muisti_palailee_patkittain_();

#define muistaakseni(i) spede::muistaakseni(i)
#define kuulemma spede::kuulemma()
#define kymppitonni spede::luku(10000)
#define lottovoittaja spede::lottovoittaja
#define tupla_uuno spede::tupla_uuno
#define ynnee spede::ynnee
#define vahentee spede::vahentee
#define kertoo spede::kertoo
#define jakkaa spede::jakkaa
#define jiannos spede::jiannos
#define sama_se spede::sama_se
#define vahemman spede::vahemman
#define ei_oo spede::ei_oo
#define seka spede::seka
#define tahi spede::tahi
#define pituus spede::pituus
#define pala spede::pala
#define koodi spede::koodi
#define merkki spede::merkki
#define luvuksi spede::luvuksi

#endif
