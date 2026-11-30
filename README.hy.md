# ECOGRAMA — Սպեկտրոգրամների խմբագիր և ձայնի վերականգնում՝ ընտրեք սպեկտրոգրամի վրա, վերանորոգեք, արտահանեք։

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · **Հայերեն** · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Տարբերակ՝ 0.1.0-alpha.1 · Վերջին թարմացում՝ 2026-11-22

🌐 https://ecograma.chiuta.ro

## Կարգավիճակ

Վաղ կմախք (նախաալֆա)․ աշխատանքային տարածքը կառուցվում է, և թեստերն անցնում են CI-ում։ Յուրաքանչյուր նախատեսված հնարավորություն բաց խնդիր է `docs/issues/`-ում։

## Նախատեսվող շրջանակ

- STFT կարգավորվող պատուհանով և քայլով, գունային քարտեզներ (viridis, magma, մոխրագույն երանգներ) և WAV-ի ընթերցում/գրառում (16/24-բիթանոց PCM, 32-բիթանոց լողացող կետով թիվ)։
- Սպեկտրոգրամի տեսք egui-ում՝ մեծացմամբ և տեղաշարժով։
- Ուղղանկյուն և լասո ընտրություններ, որոնք ստեղծում են ժամանակ–հաճախականություն դիմակ, որը թուլացվում է համընկնումով գումարման (overlap-add) վերասինթեզով։
- Սպեկտրալ վերանորոգում՝ հարակից կադրերի ինտերպոլյացիայով, և աղմուկի հեռացում, որը հայտնաբերում է 50/60 Hz և ներդաշնակներ։
- CLAP պլագինի փաթեթավորիչ (VST3՝ ավելի ուշ) և որոշում, թե ինչպես վարվել `cathar`-ի հետ՝ կախված լինել, փոխգործել կամ ներդրում կատարել բնօրինակ նախագծում։

Սրանցից և ոչ մեկը դեռ իրականացված չէ․ յուրաքանչյուր կետ բաց խնդիր է `docs/issues/`-ում։

## Կառուցում և փորձարկում

```bash
cargo test --workspace
cargo run -p ecograma-cli -- selftest 64 8
```

## Մասնակցեք

Կարդացեք `CONTRIBUTING.md`-ը, `docs/issues/`-ից ընտրեք `good first issue` պիտակով խնդիր և բացեք pull request։ Ոչ մի ներդրում շատ փոքր չէ․ աղյուսակի տողը, թեստը կամ թարգմանությունը նույնպես հաշվում են։

## Անկախ իրականացում

Գրված է հանրային բնութագրերի և դասագրքերի հիման վրա․ երրորդ կողմի ոչ մի սկզբնական կոդ չի պատճենվել (տես `CLEANROOM.md`)։

## Արտոնագիր

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio)։

## Աջակցություն

Trade-free՝ առանց հետևման, առանց գովազդի։ Եթե օգտակար է, կարող եք աջակցել հեղինակին՝ https://buymeacoffee.com/echo.of.the.strings
