### Everything Peeko says and shows, in Turkish. How to add a language: CLAUDE.md.
###
### Peeko says "sen". What is filled in never gets a suffix, because the right one depends on it.

decimal = ,
thousands = .
price = { $n }
percent = %{ $n }
degrees = { $n }°C
change = { $sign }%{ $n }
date = { $month ->
    [1] { $day } Oca
    [2] { $day } Şub
    [3] { $day } Mar
    [4] { $day } Nis
    [5] { $day } May
    [6] { $day } Haz
    [7] { $day } Tem
    [8] { $day } Ağu
    [9] { $day } Eyl
    [10] { $day } Eki
    [11] { $day } Kas
   *[12] { $day } Ara
}

## While Peeko does something. At most 24 characters.

act-giggle =
    .a = Hihi. Gıdıklanıyorum.
    .b = Yapma. Yok, yap yap.
act-love =
    .a = Ayy. Ben de seni.
    .b = Oh, ne güzel. Devam.
act-jump =
    .a = Yuppii!
    .b = Gördün mü onu?
act-wave =
    .a = Selam!
    .b = Yine ben.
act-surprise =
    .a = Ay! Sen miydin?
    .b = Ödümü kopardın.
act-dizzy =
    .a = Her yer dönüyor.
    .b = Çok... fazla... tık.
act-chase =
    .a = Gel buraya, kuyruk!
    .b = Az kaldı, az!
act-sit =
    .a = Azıcık oturayım.
    .b = Burası pek rahatmış.
act-blocks =
    .a = Dur, bir şey yapayım.
    .b = Bloklar! Bayılırım.
act-blocks-steady = Yavaş... yavaş...
act-blocks-falls = Eyvah!
act-blocks-fell = Bilerek yaptım.
act-blocks-stands = Durdu! Bak, bak!
act-yawn =
    .a = Aaah... pardon.
    .b = Geç mi oldu ya?
act-doze = Gözümü dinlendiriyorum.
act-snore = Zzz...
act-dream =
    .a = Mmm... minik balık...
    .b = Zzz... blup... zzz...
act-wake =
    .a = Hı? Uyumuyordum ki.
    .b = Beş dakika daha...
act-rain =
    .a = Şemsiyeyi açtım!
    .b = Bana damla değmez.
act-snow =
    .a = Kar! Kar! Kar!
    .b = Hapşu! Pardon.
act-cold =
    .a = Brrr. Tam atkı havası.
    .b = Dışarısı buz gibi.
act-sun =
    .a = Güneş gözümü aldı.
    .b = Yakıştı mı?
act-work =
    .a = Bir agent çalışıyor.
    .b = Çalışkan balık.
act-ask =
    .a = Seni bekleyen var.
    .b = Tık tık. Sana geldiler.
act-done =
    .a = Bitti bile!
    .b = Bu iş tamam.
act-hungry =
    .a = Limit azaldı.
    .b = Bir kırıntı kalmış.
act-fed =
    .a = Limit tazelendi!
    .b = Kap yine dolu.
act-toss =
    .a = Yazı mı, tura mı?
    .b = Kurlar bugün sakin.
act-rise =
    .a = Bir fiyat epey çıktı.
    .b = Para dalgayla çıktı.
act-sink =
    .a = Bir fiyat epey düştü.
    .b = Para suya daldı.

## What Peeko says about the computer, the weather and the settings. At most 48 characters.

say-looking = Dur, bir bakayım...
say-low_battery =
    .a = Pil bitmek üzere. Şarj aleti nerede?
    .b = Pilimiz azaldı. Fişe takar mısın?
say-hot_cpu =
    .a = Öff. CPU çok ısındı.
    .b = CPU kaynıyor. Bir cam mı açsak?
say-hot_gpu =
    .a = Öff. GPU çok ısındı.
    .b = GPU kaynıyor. Ben serin su severim.
say-full_ram =
    .a = Burası çok kalabalık. RAM dolmak üzere.
    .b = RAM dolmak üzere. Büyük bir şey kapatsan?
say-busy_cpu =
    .a = CPU harıl harıl çalışıyor. Ben izliyorum.
    .b = CPU meşgul. Büyük bir iş mi var?
say-busy_gpu =
    .a = GPU harıl harıl çalışıyor. Oyun mu bu?
    .b = GPU meşgul. Ben de izleyebilir miyim?
say-cooled =
    .a = Ohh. Şimdi oldu.
    .b = Silkelendim, serinledim.
say-calm =
    .a = Burada her şey sakin.
    .b = Sessiz sakin. Tam sevdiğim gibi.
    .c = Her şey yolunda. Baktım.
    .d = Bugün sular durgun.
    .e = Dert edecek bir şey yok.

say-snow-now = Kar her an başlayabilir. Dışarı bak!
say-snow-soon = Bir saate kalmaz kar yağar. Kalın çorap?
say-snow-later = Bir iki saate kar var. Kalın çorap?
say-storm-now = Fırtına her an kopabilir. Evde mi kalsak?
say-storm-soon = Bir saate kalmaz fırtına var. Evde mi kalsak?
say-storm-later = Bir iki saate fırtına var. Evde mi kalsak?
say-rain-now = Yağmur her an başlayabilir. Şemsiye?
say-rain-soon = Bir saate kalmaz yağmur yağar. Şemsiye?
say-rain-later = Bir iki saate yağmur var. Şemsiye?

say-asking = Neyi değiştireyim?
say-not_saved = Bunu kaydedemedim.

## News about AI agents. $name is a folder of up to 20 characters. At most 48 characters.

say-waits = { $name } senden cevap bekliyor.
say-done = { $name } bitti. Gel de bak!
say-limit-low = { $limit ->
    [session] Dikkat, 5 saatlik limit %{ $percent } doldu.
    [week] Dikkat, haftalık limit %{ $percent } doldu.
   *[other] Dikkat, { $name } limiti %{ $percent } doldu.
}
say-limit-anew = { $limit ->
    [session] Afiyet olsun, 5 saatlik limit yenilendi!
    [week] Afiyet olsun, haftalık limit yenilendi!
   *[other] Afiyet olsun, { $name } limiti yenilendi!
}

## News about exchange rates. Two lines of at most 26 characters each. They are daily reference
## rates, not live ones: only what happened, never what to do about it.

say-rate-rose =
    { $name } bir günde %{ $change } çıktı.
    Fiyatı { $price } { $home }.
say-rate-fell =
    { $name } bir günde %{ $change } düştü.
    Fiyatı { $price } { $home }.
say-gold-rose =
    Altın günde %{ $change } çıktı.
    Gramı { $price } { $home }.
say-gold-fell =
    Altın günde %{ $change } düştü.
    Gramı { $price } { $home }.

## When Peeko cannot answer in a chat. At most 48 characters.

say-chat-no_key = Konuşmak için bir anahtar lazım.
say-chat-no_wallet = Sistemin parola kasasına ulaşamıyorum.
say-chat-bad_key = Bu anahtar hiçbir kapıyı açmadı. Başka var mı?
say-chat-no_credit = Claude hesabında kredi kalmamış.
say-chat-too_fast = Sorular birikti. Bir dakika soluklanayım.
say-chat-offline = Ulaşamadım. İnternet var mı?
say-chat-busy = Claude'un işi başından aşkın. Birazdan?
say-chat-refused = Buna cevap vermesem daha iyi.
say-chat-lost = Lafın ucunu kaçırdım. Bir daha sorar mısın?

say-chat-hello = Buradayım. Ne var ne yok?
say-chat-thinking = Düşünüyorum...
say-chat-personality = Sohbette nasıl biri olayım?
say-memory-ask = Seni hatırlayayım mı?
say-memory-kept = Duruyorlar ama göndermiyorum.
say-memory-empty = Aklım bomboş.
say-memory-some = Aklımda bunlar var.

## Small lines on the pages

note-no_sessions = Açık oturum yok.
note-resting = { $idle ->
    [one] Bir oturum var, dinleniyor.
   *[other] { $idle } oturum var, hepsi dinleniyor.
}
note-and_idle = ve dinlenen { $idle } oturum
note-and_busy = ve çalışan { $busy } oturum daha
note-and_both = ve { $busy } çalışan, { $idle } dinlenen daha
note-no_claude = Claude Code'u bulamadım.
note-asking = Soruyorum...
note-rates = { $home } olarak, { $date }.
note-no_rates = Şu an soramıyorum.
note-searching = Arıyorum...
note-unknown_place = Böyle bir yer bilmiyorum.
note-no_search = Şu an arayamıyorum.

outside = { $temp }°C, { $sky }
outside-feels = { $temp }°C, { $sky }, hissedilen { $feels }°
sky-clear = açık
sky-cloudy = bulutlu
sky-fog = sisli
sky-rain = yağmurlu
sky-snow = karlı
sky-storm = fırtınalı

## Names in front of a row: as short as "Battery"

limit-session = 5 saat
limit-week = Hafta
money-gold = Altın 1 g

## The settings. The names have room for about 18 characters, the values for about 13.

set-closing = Kapatma
set-position = Yükseklik
set-energy = Enerji
set-sleep = Uykuya dalma
set-language = Dil
set-shows_heat = Isınınca çık
set-cpu_limit = CPU sıcak sınırı
set-gpu_limit = GPU sıcak sınırı
set-shows_rain = Yağmurdan önce çık
set-watches_claude = Claude Code'u izle
set-tells_waiting = Bekleyeni söyle
set-tells_limits = Limitleri söyle
set-tells_done = Biteni söyle
set-rates_in = Para birimin
set-first_rate = Birinci
set-second_rate = İkinci
set-third_rate = Üçüncü
set-tells_rates = Kur için çık
set-chats = Claude ile sohbet
set-smarts = Zeka
set-humor = Mizah
set-seriousness = Ciddiyet
set-warmth = Samimiyet
set-curiosity = Merak
set-remembers = Beni hatırla

value-button = düğmeyle
value-outside = her tıkla
value-calm = sakin
value-normal = normal
value-playful = oyuncu
value-soon = 5 dk sonra
value-late = 15 dk sonra
value-never = hiç
value-system = sistemin dili
value-short = 30 sn sürerse
value-medium = 2 dk sürerse
value-long = 5 dk sürerse
value-yes = evet
value-no = hayır
value-top = en üst
value-bottom = en alt
value-nothing = hiçbiri
value-no_currency = seçilmedi
value-big_change = günde %2 ise

## Fixed texts of the bubble

page-locale = tr_TR
page-percent = %{ $n }
page-battery = Pil
page-outside = Dışarısı
page-asleep = uykuda
page-waits = seni bekliyor
page-works = çalışıyor
page-graph_about = Son 7 gün ve bir önceki güne göre değişim.
page-data_by = Kaynak:
page-data_by_start = Kaynak:
page-and = ve
page-city = Şehir
page-no_city = Seçmek için tıkla
page-forget_city = Şehri unut
page-agents_about = Claude'un açık oturumlarını ve planının ne kadarını kullandığını gösterir. Son cevap bir soru mu diye de bakarım. Hiçbirini saklamam, bir yere göndermem.
page-rates_about = Döviz ve altının günlük referans kurları, merkez bankalarından. Bankalar ve dövizciler başka fiyat verir.

page-chat = Sohbet
page-you = Sen:
page-write = Peeko'ya yaz
page-send = Gönder
page-hint_computer = Bilgisayarım nasıl?
page-hint_outside = Dışarısı nasıl?
page-hint_day = Bugün ne yaptın?
page-retry = Tekrar dene
page-add_key = Anahtar ekle
page-new_key = Anahtarı değiştir
page-key_about = Claude hesabından alacağın bir API anahtarıyla konuşurum. Her cevabın küçük bir ücreti var, o hesaptan düşer. Anahtar bilgisayarının parola kasasında durur.
page-personality = Kişilik
page-key = Anahtar
page-paste_key = Yapıştırmak için tıkla
page-key_stored = parola kasasında
page-key_asking = Bakıyorum...
page-forget_key = Anahtarı sil
page-chat_about = Yazdıkların, bilgisayarının durumu, hava ve kurlar Claude'a gider. Cevapların ücreti hesabından düşer.
page-get_key = Anahtar almak için:

page-memory = Hafıza
page-memory_about = Sohbette öğrendiğim birkaç şeyi not ederim: adın, neyle uğraştığın, neyi sevdiğin. Notlar bu bilgisayarda durur, her soruyla birlikte Claude'a gider. İstediğini buradan silersin.
page-memory_empty = Henüz not almadım. Öğrendikçe buraya yazarım. Notlar her soruyla birlikte Claude'a gider.
page-memory_sent = Her soruyla Claude'a gider.
page-forget_note = Bunu unut
page-forget_notes = Hepsini unut
page-noted = aklımda
page-forgotten = unuttum

page-computer = Bilgisayar
page-agents = Agent'lar
page-rates = Kurlar
page-habits = Huylar
page-heat = Isı
page-weather = Hava
page-reset = Sıfırla
page-sure = Onay?

page-close = Kapat
page-settings = Ayarlar
page-back = Geri
