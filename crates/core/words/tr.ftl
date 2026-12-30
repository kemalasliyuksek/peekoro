### Everything Peeko says and shows, in Turkish. How to add a language: CLAUDE.md.
###
### Peeko says "sen". What is filled in never gets a suffix, because the right one depends on it.

decimal = ,
thousands = .
price = { $n }
amount = { $n } { $unit }
percent = %{ $n }
degrees = { $n }°C
change = { $sign }%{ $n }
number = { $n }
unit-kb = KB/sn
unit-mb = MB/sn
unit-gb = GB/sn
size-gb = { $n } GB
size-tb = { $n } TB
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
act-music =
    .a = La la laaa...
    .b = Oo, sesini aç biraz!
act-stretch =
    .a = Geriiin... oh be!
    .b = Ooh, iyi geldi.
act-shell =
    .a = Deniz bunu getirmiş!
    .b = Aa, kabuk!
act-shell-listen = İçinden deniz geliyor!
act-shell-keep = Bunu saklıyorum!

## What Peeko says about the computer, the weather and the settings. At most 48 characters.

say-looking = Dur, bir bakayım...
say-low_battery =
    .a = Pil bitmek üzere. Şarj aleti nerede?
    .b = Pilimiz azaldı. Fişe takar mısın?
say-hot_cpu =
    .a = Öff. CPU çok ısındı.
    .b = CPU kaynıyor. Bir cam mı açsak?
# Who makes it hot, and who is first on the card
say-most-hot = CPU { $temp }°C. En çok { $name } çalışıyor.
say-most-cpu = En çok { $name } çalışıyor.
say-most-ram = En çok yeri { $name } kaplıyor.
say-most-gpu = GPU'yu en çok { $name } kullanıyor.
say-most-gpu_memory = En çok GPU belleği: { $name }.
say-most-nobody = GPU'yu kullanan uygulama görmüyorum.
say-gpu-asleep = GPU uyuyor. Onu uyandırmayayım.
say-gpu-unseen = Burada bir GPU göremiyorum.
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
break-ask =
    .a = Biraz gerinelim mi?
    .b = Küçük bir mola versek mi?
break-again =
    .a = Hâlâ buradayız. Hadi, benimle gerin.
    .b = Mola hâlâ bizi bekliyor.
break-back =
    .a = Hoş geldin!
    .b = Geldin demek! Mola iyi geldi mi?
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
    [gemini_session] Dikkat, 5 saatlik Gemini limiti %{ $percent } doldu.
    [gemini_week] Dikkat, haftalık Gemini limiti %{ $percent } doldu.
   *[other] Dikkat, { $name } limiti %{ $percent } doldu.
}
say-limit-anew = { $limit ->
    [session] Afiyet olsun, 5 saatlik limit yenilendi!
    [week] Afiyet olsun, haftalık limit yenilendi!
    [gemini_session] Afiyet olsun, 5 saatlik Gemini limiti yenilendi!
    [gemini_week] Afiyet olsun, haftalık Gemini limiti yenilendi!
   *[other] Afiyet olsun, { $name } limiti yenilendi!
}

say-disk = Disk dolmak üzere, yalnızca { $room } kaldı.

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
say-chat-no_web = Claude hesabında web araması kapalı.
say-chat-refused = Buna cevap vermesem daha iyi.
say-chat-lost = Lafın ucunu kaçırdım. Bir daha sorar mısın?
# Claude sonucu söylemeyi unutursa ve bunun kuru yoksa
say-converted = { $given } = { $result }
say-no_conversion = Şu an bunun kurunu bilmiyorum.
say-chat-spent = Bu ayın bütçesi bitti. Artıralım mı?

# Kullanıcının sohbette istediği uygulamalar
say-app-opening = Açıyorum: { $names }
say-app-which = Birden fazla var. Hangisi olsun?
say-app-several = Hangisi? { $names }
say-app-more = ve { $n } tane daha
say-app-unknown = { $name } diye bir şey bulamadım.
say-app-too_many = Yavaş! Bir seferde en çok { $n } tane.
say-app-none_open = Açık bir pencere görmüyorum.
say-app-unseen = Burada açık olanları göremiyorum.
say-app-off = Uygulamalar ayarlarımda kapalı.
say-app-failed = { $name } açılmadı.
say-app-gone = { $name } artık açık değil.
say-web-off = İnternete bakmak ayarlarımda kapalı.
say-web-alone = Tek tek gidelim. Aramayı ayrıca sorsana.
say-music-off = Müzik ayarlarımda kapalı.
say-music-nothing = Şu an çalan bir şey bulamadım.
say-music-cannot = Çalan uygulama buna izin vermiyor.
say-music-volume = Şu an sesine erişemiyorum.
say-music-many = Yavaş! Bir seferde en çok { $n } tane.
say-wear-missing = Henüz benim değil: { $name }.
say-computer-off = Bilgisayarı yönetmem ayarlarımda kapalı.
say-computer-cannot = Bu bilgisayarda bunu yapamıyorum.
say-computer-not_mine = Rahatsız Etmeyin'i ben açmadım ki.
computer-quiet = Peeko'dan sen istedin
computer-focus = Peeko ile odaklanıyorsun

say-chat-hello = Buradayım. Ne var ne yok?
say-chat-thinking = Düşünüyorum...
say-chat-searching = İnternete bakıyorum...
say-memory-ask = Seni hatırlayayım mı?
say-memory-kept = Duruyorlar ama göndermiyorum.
say-memory-empty = Aklım bomboş.
say-memory-some = Aklımda bunlar var.

## Geri sayım, alarm ve kronometre. $name kullanıcının verdiği ad, en çok 20 karakter.
## En çok 48 karakter.

# Biri bitince
say-rings-countdown = Süre doldu! { $length } bitti.
say-rings-countdown_named = Süre doldu! { $name } seni bekliyor.
say-rings-alarm = Saat { $time }! Alarmın çalıyor.
say-rings-alarm_named = Saat { $time }! { $name }.
say-rings-focus = Odak süren bitti. Eline sağlık!
# Peekoro kapalıyken ya da bilgisayar uykudayken
say-rings-countdown_missed = Geri sayım { $time } gibi bitti. Ben yoktum.
say-rings-alarm_missed = { $time } alarmını kaçırdım. Ben yoktum.
say-rings-focus_missed = Odak { $time } gibi bitti. Ben yoktum.
# Kurulamayınca
say-timer-full = En çok { $n } tane tutabiliyorum. Birini silsek?
say-timer-many_repeats = En çok { $n } tekrarlayan alarm olur. Birini sil.
say-timer-past = O saat çoktan geçti.
say-timer-long = O çok uzun. En çok 24 saat sayarım.
say-timer-far = O çok uzak. En çok bir yıl sonrası olur.
say-timer-long_focus = Odak en çok { $hours } saat sürer.
say-timer-focusing = Zaten odaktayız.
say-timer-unknown = Hmm, bu olmadı. Başka türlü söyler misin?

# Ayarlarda, bütçenin altında
note-spent = Bu ay şimdiye kadar yaklaşık { $dollars } dolar

# Kartlar. Adlara 18, satırlara 20 karakter kadar yer var.
note-countdown = Geri sayım
note-alarm = Alarm
note-stopwatch = Kronometre
note-focus = Odak
note-paused = durdu
note-lap = tur { $lap } · { $time }
note-alarm_today = bugün, { $left }
note-alarm_tomorrow = yarın, { $left }
note-alarm_later = { $days } gün sonra
note-minutes = { $minutes } dk
# Yeni biten bir geri sayımın süresi
note-for_seconds = { $seconds } saniye
note-for_minutes = { $minutes } dakika
note-for_both = { $minutes } dakika { $seconds } saniye
note-hours = { $hours } sa
note-hours_minutes = { $hours } sa { $minutes } dk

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
note-no_antigravity = Antigravity'yi bulamadım.
note-antigravity_silent = Antigravity söylemiyor.
note-asking = Soruyorum...
note-rates = { $home } olarak, { $date }.
note-rates_coins = { $home } olarak, { $date }, coin { $coins }.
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
sky-feels = { $sky }, hissedilen { $feels }°

## Hava sayfasında. Ad ve değer yarım satırı paylaşır: yaklaşık 20 karakter.

fact-wind = Rüzgâr
fact-kmh = { $n } km/sa
fact-humidity = Nem
fact-sunrise = Gün doğumu
fact-sunset = Gün batımı
fact-rain = Yağış
fact-mm = { $n } mm
fact-uv = UV
fact-uv_low = { $n }, düşük
fact-uv_moderate = { $n }, orta
fact-uv_high = { $n }, yüksek
fact-uv_higher = { $n }, çok yüksek
fact-uv_extreme = { $n }, aşırı

## Names in front of a row: as short as "Battery"

limit-session = 5 saat
limit-week = Hafta
money-gold = Altın 1 g

## The settings. The names have room for about 18 characters, the values for about 13.

set-closing = Balonu kapatma
set-position = Ekrandaki yerim
set-energy = Enerji
set-sleep = Uykuya dalma
set-language = Dil
set-shows_heat = Isınınca haber ver
set-cpu_limit = CPU sıcak sınırı
set-gpu_limit = GPU sıcak sınırı
set-shows_rain = Yağmurdan önce haber ver
set-watches_claude = Claude Code'u izle
set-watches_gemini = Gemini limitlerini izle
set-tells_waiting = Bekleyen olunca
set-tells_limits = Limit değişince
set-tells_done = İş bitince
set-rates_in = Para birimin
set-first_rate = Birinci
set-second_rate = İkinci
set-third_rate = Üçüncü
set-fourth_rate = Dördüncü
set-fifth_rate = Beşinci
set-tells_rates = Kur oynayınca haber ver
set-chats = Claude ile sohbet
set-smarts = Zeka
set-humor = Mizah
set-seriousness = Ciddiyet
set-warmth = Samimiyet
set-curiosity = Merak
set-remembers = Beni hatırla
set-theme = Görünüm
set-tips = İpuçları
set-sounds = Ses
set-budget = Aylık bütçe
set-opens_apps = Uygulama aç ve listele
set-searches_web = İnternete bak
set-controls_computer = Bilgisayarı yönet
set-colour = Renk
set-shows_music = Çalanı göster
set-breaks = Mola hatırlat
set-focus_quiet = Odakta sessizlik
set-focus_waiting = Bekleyen agent bölebilir
set-plays_hidden = Kenarda oyna
set-opens_with = Açılış sekmesi
set-wears_head = Başımda
set-wears_face = Yüzümde
set-wears_neck = Boynumda

value-button = düğmeyle
value-outside = dışarı tıklayarak
value-calm = sakin
value-normal = normal
value-playful = oyuncu
value-soon = 5 dk sonra
value-late = 15 dk sonra
value-never = hiç
value-off = kapalı
value-when_out = yanındayken
value-by_itself = kendiliğimden de
value-system = sistemin dili
value-short = 30 sn
value-medium = 2 dk
value-long = 5 dk
value-yes = evet
value-no = hayır
value-top = en üst
value-bottom = en alt
value-nothing = hiçbiri
value-no_currency = seçilmedi
value-big_change = günde %2 ise
value-as_system = sisteme göre
value-light = açık
value-dark = koyu
value-rose = pembe
value-lavender = lavanta
value-golden = altın
value-mint = nane
value-ocean = okyanus
value-coal = kömür
value-no_limit = sınırsız
value-budget = { $n } dolar
value-minutes = { $n } dk
value-last = son baktığın
value-beanie = bere
value-straw_hat = hasır şapka
value-crown = taç
value-flower = papatya
value-glasses = gözlük
value-monocle = tek gözlük
value-scarf = atkı
value-bow_tie = papyon
value-starfish = denizyıldızı
value-sailor_cap = kaptan şapkası
value-pirate_hat = korsan şapkası
value-goggles = yüzücü gözlüğü
value-necklace = kabuklu kolye
value-garland = çiçek kolye

## Fixed texts of the bubble

page-locale = tr_TR
page-percent = %{ $n }
page-battery = Pil
page-disk = Disk
page-network = Ağ
page-fans = Fanlar
page-rpm = dev/dk
page-today = Bugün
page-asleep = uykuda
page-waits = seni bekliyor
page-works = çalışıyor
page-graph_about = Son 7 gün ve bir önceki güne göre değişim.
page-nothing_here = Burada gösterecek bir şey yok.
page-graph_only = Son 7 gün.
page-change_only = Bir önceki güne göre değişim.
page-data_by = Kaynak:

page-chat = Sohbet
page-write = Peeko'ya yaz
page-send = Gönder
page-hint_computer = Bilgisayarım nasıl?
page-hint_act = Takla at!
page-retry = Tekrar dene
page-add_key = Anahtar ekle
page-new_key = Anahtarı değiştir
page-more_budget_now = Bütçeyi değiştir
page-key_about = Claude hesabından alacağın bir API anahtarıyla konuşurum. Her cevabın küçük bir ücreti var, o hesaptan düşer. Anahtar bilgisayarının parola kasasında durur.

page-noted = aklımda
page-forgotten = unuttum

# Geri sayım, alarm ve kronometre kartlarında. İlk dördü az yeri olan düğmeler.
page-add_minute = +1 dk
page-apps_open = Açık uygulamalar
page-apps_which = Hangisi açılsın?
page-web_sources = Baktığım yerler
page-use_cpu = CPU'yu kullananlar
page-use_ram = Belleği kullananlar
page-use_gpu = GPU'yu kullananlar
page-use_igpu = iGPU'yu kullananlar
use-unseen = Masaüstü eksik olabilir
use-looking = Bakıyorum…
use-nobody = Kullanan uygulama yok
# What runs in a login without a desktop
use-session = Oturum
# Parts of the system, by what they are for
use-firewall = Güvenlik duvarı
use-profiles = Güç profilleri
use-permissions = Uygulama izinleri
use-authorization = Yetki onayı
use-sound = Ses
use-messages = Uygulama iletişimi
use-network = Ağ
use-power = Pil ve güç
use-nvidia = NVIDIA güç yönetimi
use-asus = ASUS donanımı
use-printers = Yazıcılar
use-colors = Renk profilleri
use-disks = Diskler
use-cards = Akıllı kart
use-accessibility = Erişilebilirlik
use-push = Anlık bildirimler
use-megabytes = { $n } MB
use-gigabytes = { $n } GB
page-snooze = +5 dk
page-done = Tamam
page-lap = Tur
page-undo = Geri al
page-deleted = silindi
page-pause = Duraklat
page-next = Sonraki
page-previous = Önceki
page-ten_back = 10 saniye geri
page-ten_ahead = 10 saniye ileri
page-mute = Sesi kapat
page-unmute = Sesi aç
page-volume = Ses düzeyi
page-track_place = Parçadaki yer
page-live = Canlı
page-resume = Devam et
page-delete = Sil
# Araçlar sayfasında. Düğmelere 8 karakter sığar.
page-tools = Araçlar
# Qt tarihi böyle yazar: d gün, MMMM ay, dddd haftanın günü
page-date = d MMMM dddd
page-focus = Odak
page-countdown = Geri sayım
page-alarm = Alarm
page-stopwatch = Kronometre
page-alarm_hour = Alarmın saati
page-alarm_minute = Alarmın dakikası
page-start = Başlat
page-set_alarm = Kur
page-focus_end = Bitir
page-today_alarm = bugün
page-tomorrow = yarın
page-minutes = dk
page-days = gün
page-daily = her gün
page-weekdays = hafta içi
page-weekend = hafta sonu
page-alarms_full = En çok üç tane tutabiliyorum. Önce birini sil.
page-tools_full = En çok dört kart tutabiliyorum. Önce birini sil.
# When it is over
page-focus_more = 5 dk daha
page-focus_break = Mola

page-computer = Bilgisayar
page-agents = Agent'lar
page-rates = Kurlar

page-close = Kapat
page-minimize = Küçült
page-maximize = Büyüt
page-restore = Önceki boyut
page-settings = Ayarlar
page-back = Geri

# Below the quick settings in the bubble. It opens the window.
page-all_settings = Tüm ayarları aç

## The window: its sections, what Peeko says in each, and what is behind it

page-general = Genel
page-group_watch = Neye bakarım
page-group_talk = Benimle konuş
page-line_general = Burada ne istersen değiştir.
page-about_general = Çoğu zaman kenarda dururum. Fareyi kenara getirince çıkarım.
page-panel = Panel
page-line_panel = Panelimi istediğin gibi diz.
page-tabs = Sekmeler
page-tab_off = kapalı
page-more_opens_with = Seçtiğin sekme kapalıysa ya da son baktığın Hava'ysa Bilgisayar açılır.
page-about_panel = Panelimin her sayfasında nelerin hangi sırayla duracağını seç. Gizlediklerine de bakmayı sürdürürüm, mesela ısınınca haber veririm.
page-piece_cpu = İşlemci (CPU)
page-piece_igpu = Tümleşik grafik (iGPU)
page-piece_gpu = Ekran kartı (GPU)
page-piece_ram = Bellek (RAM)
page-piece_disk = Disk ve boş alan
page-piece_network = Ağ
page-piece_sessions = Oturumlar
page-piece_limits = Claude limitleri
page-piece_gemini = Gemini limitleri
page-piece_graph = Son 7 günün grafiği
page-piece_change = Bir önceki güne göre değişim
page-piece_hours = Önümüzdeki saatler
page-piece_facts = Ayrıntılar
page-piece_days = Haftalık tahmin
page-piece_clock = Saat ve tarih
page-piece_repeats = Tekrarlayan alarmlar
page-move_up = Yukarı taşı: %1
page-move_down = Aşağı taşı: %1
page-more_sides = Üstteki fiyatın solunda, alttaki sağında durur.
page-more_panel = Bilgisayarında olmayanlar panelde görünmez. Agent'lar, Kurlar ve Hava, açtığında buraya da gelir.
page-wardrobe = Gardırop
page-line_wardrobe = Bana ne yakışır?
page-about_wardrobe = Başıma, yüzüme, boynuma birer tane. Seçtiğini hemen takarım.
page-more_wardrobe = Bazen oraya başka bir şey takmam gerekir, mesela müzik dinlerken kulaklığımı. O zaman seninkini kısa süreliğine çıkarırım.
page-showcase = Vitrin
page-try_on = Birini seç, üstümde dene.
page-shall_we = Alalım mı?
page-too_few = Kabuğumuz yetmiyor: { $n } tane daha lazım.
page-buy = Al
page-yours = senin
page-shells = Kabuklar: { $n }
page-no_shells = Şu an kabuklarıma ulaşamıyorum, o yüzden bir şey alamayız.
page-more_showcase = Her gün ilk çıkışımda deniz bana kabuk getirir. Çiçeğimi suladığımı görürsen bir tane daha bulurum, en çok da çiçek açınca. Bir gün uğramazsan hiçbiri eksilmez.
page-line_computer = Bir şey ısınırsa haber veririm.
page-about_computer = İşlemciye, ekran kartına, fanlara, diskin ne kadar dolduğuna ve ağdan ne kadar veri geçtiğine bakarım, içine bakmam. Bunun için internete çıkmam.
page-line_weather = Şemsiyem hazır.
page-about_weather = Havayı internetten sorarım. Bunun için yalnızca yazdığın şehri ve yerini gönderirim. Sohbette önümüzdeki iki haftayı da sorabilirsin.
page-line_agents = Onlar çalışır, ben gözlerim.
page-about_agents = Claude'un oturumlarına, limitlerine ve son cevabın soru olup olmadığına bakarım. Hiçbirini saklamam, bir yere göndermem.
page-line_rates = Yazı mı, tura mı?
page-about_rates = Referans kurları internetten sorarım, birkaç coin de var. Günde bir kez gelirler, canlı değiller. Bankalar, dövizciler ve borsalar başka fiyat verir. Sohbette para da çeviririm.
page-line_chat = Konuşalım mı?
page-about_chat = Yazdıkların, saat, bilgisayarının durumu, hava, kurlar ve kurduğun alarmlarla sayaçlar Claude'a gider. Hafızam açıksa notlarım da gider. Cevapların ücreti Claude hesabından düşer.
page-line_personality = Sohbette nasıl biri olayım?
page-about_personality = Her özellik ayrı ayarlanır ve bir sonraki cevabımda belli olur.
page-about_memory = Sohbette öğrendiğim birkaç şeyi not ederim. Notlar bu bilgisayarda durur ve her soruyla birlikte Claude'a gider.

# Headings above a group of settings
page-peeko = Peeko
page-app = Uygulama
page-tell_when = Ne zaman haber vereyim?
page-notes = Notlar

# The small line below a setting
page-more_position = Kenar boyunca, yukarıdan aşağı
page-more_starts_itself = Kenarda beklerim, pencere açılmaz
page-more_energy = Kendi kendime ne kadar oynadığım
page-more_sleep = Dışarıdayken benimle ilgilenmezsen
page-more_tips = Başka sözüm yokken, en çok iki saatte bir
page-more_sounds = Alarm ya da geri sayım bitince
page-more_colour = Ben de değişirim
page-more_shows_music = Altımdaki kartta. Hiçbir yere yazmam.
page-more_breaks = Bu kadar süre ara vermezsen
page-more_focus_quiet = Süre bitene kadar Rahatsız Etmeyin açık kalır
page-more_focus_waiting = Odaktayken de haber veririm, gerisi bitişi bekler
page-more_plays_hidden = Saklanırken oynarım, sen odaklanınca okurum
page-more_opens_apps = Sen isteyince. Claude listeyi görmez.
page-more_searches_web = Sen isteyince. Bir soru yaklaşık 5 sent tutar.
page-more_controls_computer = Sen isteyince: kilit, ses, parlaklık, ekran görüntüsü, Rahatsız Etmeyin.
page-more_shows_heat = Sınır aşılınca kenardan çıkıp haber veririm
page-more_limits = Bazı dizüstü bilgisayarlar yük altında kendini 93-94°C'de tutar. Daha yüksek bir sınıra orada hiç ulaşılmaz.
page-more_shows_rain = İki saat içinde yağmur ya da kar bekleniyorsa
page-more_tells_waiting = Senden cevap bekliyorsa
page-more_watches_gemini = Antigravity'ye sorarım, o da bunun için boş bir sohbet tutar
page-more_tells_limits = Azalınca ya da yenilenince
page-more_tells_done = En az bu kadar sürdüyse
page-more_rates_in = Seçmezsen kurları hiç sormam
page-more_tells_rates = Bir kur günde en az %2, coin %7 değişince

# Everything else in the window
page-rates_to_show = Gösterilecek kurlar
page-starts_itself = Bilgisayar açılınca başla
page-reset_all = Ayarları sıfırla
page-reset_about = Seçtiğin şehir de silinir. Anahtarın, notların ve kabukların kalır.
page-reset = Sıfırla
page-reset_sure = Evet, sıfırla
page-delete_sure = Evet, sil
page-cancel = Vazgeç
page-save = Kaydet
page-city = Şehir
page-write_city = Bir şehir yaz
page-forget_city = Şehri unut
page-key = Claude API anahtarı
page-paste_key = Buraya yapıştır
page-key_missing = Bilgisayarının parola kasasında duracak
page-key_stored = Bilgisayarının parola kasasında duruyor
page-key_asking = Bakıyorum...
page-forget_key = Anahtarı sil
# A link follows
page-get_key = Anahtar almak için:
page-chat_is_off = Bunlar sohbet için, o da şu an kapalı.
page-go_to_chat = Sohbete git
page-personality = Kişilik
page-memory = Hafıza
page-no_notes = Henüz not almadım. Öğrendikçe buraya yazarım.
page-forget_note = Bunu unut
page-forget_notes = Hepsini unut
page-weather = Hava
# At the start of a line, a link follows
page-data_by_start = Kaynak:
page-and = ve

# The menu of the icon in the system tray
page-tray_open = Ayarları aç
page-tray_call = Peeko'yu çağır
page-tray_hide = Peeko'yu gizle
page-tray_focus = Odaklan
page-tray_minutes = dk
page-tray_focus_end = Odağı bitir
page-tray_quit = Peekoro'yu kapat

## Shown instead of Peeko where the desktop cannot keep a window at the edge of the screen

no-edge =
    Peeko bu masaüstünde henüz yaşayamıyor.

    Ekranın kenarında duruyor, bunun için de buna izin veren bir masaüstü gerekiyor. Wayland üzerinde KDE Plasma 6 izin veriyor. Plasma 5, GNOME ve X11 oturumları vermiyor.

    Bilgisayarında Plasma 6 varsa oturum açarken "Plasma (Wayland)" seçeneğini seç.

## Tips, for when there is nothing else to say. At most 48 characters.

tip-weather = Şehrini söylersen yağmuru önceden haber veririm.
tip-claude = Claude Code kullanıyorsan onu da izleyebilirim.
tip-rates = Döviz kurlarına da bakarım. Paranı seçmen yeter.
tip-chat = Konuşabiliriz. Bir Claude API anahtarı yeter.
tip-notes = İstersen sohbette öğrendiklerimi not ederim.
tip-personality = Sohbette daha şakacı olabilirim. Kişiliğe bak.
tip-startup = Bilgisayar açılınca ben de gelebilirim.
tip-position = Yerimi beğenmedin mi? Tut, sürükle beni.
tip-tray = Tepsideki simgemden de çağırabilirsin beni.
tip-energy = Çok mu hareketliyim? Enerjimi ayarlardan kıs.
tip-dizzy = Üst üste tıklama, başım dönüyor.
tip-dust = Sık ısınıyoruz. Havalandırma tozlanmış olabilir.
tip-surface = Sık ısınıyoruz. Beni sert bir yere koysana.
tip-ram = RAM sık doluyor. Açık sekmelere bakalım mı?
tip-battery = Pil sık bitiyor. Ekranı biraz kıssak mı?
tip-late = Saat geç oldu. Ben birazdan kıvrılırım.
tip-leg = Kopan bacağımı yeniden çıkarırım. Sen deneme.
tip-brain = Beynimin bir kısmını bile yenileyebilirim.
tip-gills = Bunlar saç değil, solungaç.
tip-home = Doğada tek bir yerde yaşarız: Mexico City'de.
tip-name = Aksolotl adı bir Aztek tanrısından gelir.
tip-young = Hiç büyümem. Bilim buna neoteni diyor.
tip-water = En sevdiğim su 16-18 derece. Sen de serin kal.
tip-night = Aslında gececiyim. Gündüz senin için kalkıyorum.
tip-lungs = Akciğerim de var. Bazen yüzeyde hava yutarım.
tip-worms = Solucan severim. Kabloların güvende.
tip-slurp = Çiğnemem. Ağzımı açar, hüp diye çekerim.
tip-genes = Genomum seninkinden on kat uzun.
tip-heart = Kalbimi bile onarabilirim.
tip-skin = Derimden de biraz nefes alırım.
tip-brown = Doğadaki akrabalarımın çoğu koyu kahverengi.
tip-peso = Meksika'nın 50 pesosunda ben varım. Ünlüyüm.
tip-rare = Doğada çok az kaldık. Göllere iyi bakın.
tip-egg = Yumurtadan iki haftada falan çıkarız.
tip-tiger = Kaplan semenderi yakın akrabam olur.
tip-age = 10-15 yıl yaşarız. Çoğu laptoptan uzun.
tip-feel = Biri yaklaşınca suyun kıpırtısını hissederim.
tip-octopus = Ahtapotun üç kalbi var. Bana biri yetiyor.
tip-blue = Ahtapotun kanı mavidir. Benimki değil.
tip-otter = Su samurları ayrı düşmemek için el ele tutuşur.
tip-seahorse = Denizatlarında yavruları baba taşır.
tip-jelly = Denizanasının beyni yok. Gayet iyi idare ediyor.
tip-star = Denizyıldızında kan yerine deniz suyu dolaşır.
tip-shark = Köpekbalıkları ağaçlardan daha eski.
tip-clown = Palyaço balıkları hayata erkek olarak başlar.
tip-moth = 1947'de bir bilgisayara gerçek bir güve sıkıştı.
tip-mouse = İlk bilgisayar faresi ahşaptandı.
tip-webcam = İlk web kamerası bir kahve makinesini izliyordu.
tip-email = İlk e-postayı atan, ne yazdığını unutmuş.
tip-penguin = Linux'un yaratıcısını bir kez penguen ısırmış.
tip-pixels = Baştan aşağı pikselim. Göbeğim bile köşeli.
tip-hide = Kenarın arkasında bir şey yok. Öyle duruyorum.
tip-blink = Ekrana bakarken az kırpılır. Hadi, göz kırp.
tip-window = Biraz uzağa bak. Ben burada beklerim.
tip-clipboard = Son kopyaladıkların Meta+V'de duruyor.
tip-emoji = Meta+. emojileri açar. Ahtapot da var.
tip-overview = Meta+W bütün pencerelerini bir arada gösterir.
tip-tiles = Meta+T ile kendi pencere düzenini çizersin.
tip-desktop = Meta+D pencereleri çeker, masaüstünü açar.
tip-half = Meta+Sol, pencereyi ekranın yarısına oturtur.
tip-tab = Sekmeyi yanlışlıkla mı kapattın? Ctrl+Shift+T.
tip-address = Ctrl+L tarayıcının adres çubuğuna atlar.
