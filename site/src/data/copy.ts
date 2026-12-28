import words from "../generated/words.json" with { type: "json" };
import type { SheetName } from "./cast.ts";

// Where the app can be had. Nothing yet: with an address, the end of the page gets a button for it.
export const DOWNLOAD: string | null = null;

export type Language = "en" | "tr";
export const LANGUAGES: Record<Language, { name: string; path: string }> = {
  en: { name: "English", path: "/" },
  tr: { name: "Türkçe", path: "/tr/" },
};

/** Something the app says, in its own words. */
export function app(language: Language, key: string, fill: Record<string, string> = {}): string {
  const text = (words[language] as Record<string, string>)[key];
  if (!text) throw new Error(`The app has no "${key}" in ${language}`);
  return text.replace(/\{ \$(\w+) \}/g, (_, name: string) => {
    if (!(name in fill)) throw new Error(`"${key}" needs ${name}`);
    return fill[name]!;
  });
}

/** A drawing or a mood, what Peeko says with it (a name in `lines` in Page.astro), and how long it rests after that. */
export type Step = readonly [SheetName | "hot" | "calm" | "asleep", string | null, number];
/** What one can choose to see, and which side of the panel belongs to it. */
export interface Choice {
  state: string;
  steps: readonly Step[];
}

export const ROOMS = ["computer", "agents", "weather", "rates", "focus", "music", "chat"] as const;
export type Room = (typeof ROOMS)[number];

export const CHOICES: Record<Exclude<Room, "music" | "chat">, readonly Choice[]> = {
  computer: [
    { state: "calm", steps: [["calm", "calm", 2600], ["calm-look", null, 2600], ["calm-sit", "sit", 2000]] },
    { state: "hot", steps: [["hot", "hot", 2600], ["hot-puff", "most", 3600], ["hot-puff", null, 1600]] },
  ],
  agents: [
    { state: "works", steps: [["calm-work", "work", 1200], ["calm-tag", null, 1200]] },
    { state: "waits", steps: [["calm-ask", "ask", 600], ["calm-ask", "waits", 2200]] },
    { state: "done", steps: [["calm-done", "done", 1600], ["calm-done", "finished", 2400]] },
    { state: "limits", steps: [["calm-hungry", "hungry", 900], ["calm-fed", "fed", 2400]] },
  ],
  weather: [
    { state: "rain", steps: [["calm-rain", "rain", 1200], ["calm-rain", "rainSoon", 2200]] },
    { state: "snow", steps: [["calm-snow", "snow", 1000], ["calm-cold", "cold", 2000]] },
    { state: "clear", steps: [["calm-sun", "sun", 2200], ["calm-butterfly", null, 1200]] },
  ],
  rates: [
    { state: "toss", steps: [["calm-toss", "toss", 2200]] },
    { state: "rise", steps: [["calm-rise", "rise", 1200], ["calm-idle", "gold", 2600]] },
    { state: "sink", steps: [["calm-sink", "sink", 2600]] },
  ],
  focus: [
    { state: "focus", steps: [["calm-book", null, 700], ["calm-idle", null, 1200]] },
    { state: "break", steps: [["calm-idle", "break", 1400], ["calm-stretch", "stretch", 2000]] },
    { state: "alarm", steps: [["calm-surprise", "alarm", 300], ["calm-jump", null, 1800]] },
  ],
}; // prettier-ignore

export const MORE = [
  ["edge", "calm-wave"], ["who", "calm-chase"], ["alerts", "calm-surprise"], ["web", "calm-telescope"],
  ["does", "calm-magic"], ["memory", "calm-think"], ["personality", "calm-giggle"], ["breaks", "calm-stretch"],
  ["carry", "calm-held"], ["order", "calm-blocks_stand"], ["tips", "calm-talk_paw"], ["start", "calm-yawn"],
] as const satisfies readonly (readonly [string, SheetName])[]; // prettier-ignore

export const PASTIMES = [
  "painting", "kite", "game", "rope", "snow_peeko", "cocoa", "ball", "ukulele", "blocks_fall", "bubbles", "plane", "somersault",
] as const; // prettier-ignore

export const PLANT = ["sprout", "leaves", "tall", "bud", "bloom"] as const;

interface Part {
  title: string;
  text: string;
  /** What Peeko promises about it, or what one should know. */
  note?: string;
}

interface Copy {
  title: string;
  description: string;
  hero: { title: string; text: string; tour: string; dress: string; soon: string };
  rooms: Record<Room, Part & { points?: string[]; choices?: string[] }>;
  more: Part & { cards: Record<(typeof MORE)[number][0], [title: string, text: string]> };
  pastimes: Part & { names: Record<(typeof PASTIMES)[number], string> };
  garden: Part & { stages: string[]; shells: string; prices: string };
  wardrobe: Part & { colour: string; head: string; face: string; neck: string };
  privacy: Part & { points: string[] };
  end: Part & { soon: string; download: string; top: string };
  chat: { ask: string; asks: { text: string; answer: string; act: SheetName }[] };
  tracks: [title: string, artist: string][];
  menu: Record<Room | "more" | "pastimes" | "garden" | "wardrobe" | "privacy", string>;
  controls: { still: string; lively: string; dark: string; light: string; language: string; skip: string; menu: string; parts: string };
  footer: string;
  peeko: { name: string; hello: string; live: string; pet: string; edge: string; sample: string; end: string; edgeLines: string[] };
  player: { play: string; pause: string; next: string; back: string };
}

export const COPY: Record<Language, Copy> = {
  en: {
    title: "Peekoro: an axolotl at the edge of your screen",
    description:
      "Peeko is a desktop pet that keeps an eye on your computer, your AI agents, the weather and exchange rates, plays your music's buttons, keeps your timers and chats with you.",
    hero: {
      title: "Someone lives at the edge of your screen.",
      text: "I'm Peeko, an axolotl. I keep an eye on your computer, your AI agents, the weather and your time. When there's nothing to say, I stay behind the edge and mind my own business.",
      tour: "Dive in with me",
      dress: "Dress me up",
      soon: "Coming soon, first to Linux with KDE Plasma",
    },
    rooms: {
      computer: {
        title: "I'm the first to feel the heat.",
        text: "Processor, graphics card, memory, disk, battery, network and fans: I watch them all. When the processor gets too hot, I turn red, look around the edge and tell you who keeps it so busy.",
        note: "None of it needs the internet.",
        choices: ["All calm", "Heat me up"],
      },
      agents: {
        title: "They work, I watch.",
        text: "While Claude Code is busy, a robot fish swims around me. It knocks on the glass when it needs your answer, and lands on my head when the job is done. The food in its bowl is what's left of your limits.",
        note: "I look at the sessions on your computer. I keep and send none of it.",
        choices: ["Working", "Waits for you", "Done", "Limits"],
      },
      weather: {
        title: "My umbrella is ready.",
        text: "Tell me your city and I'll warn you up to two hours before rain, snow or a storm. The next hours and the whole week are on my panel.",
        note: "All I send is the city you write and where it is.",
        choices: ["Rain", "Snow", "Sun"],
      },
      rates: {
        title: "Heads or tails?",
        text: "Pick up to five: currencies, gold or a few coins. When one of them moves a lot in a day, I come out and say so. What to do about it is up to you.",
        note: "These are daily reference rates, never live ones.",
        choices: ["Toss it", "Goes up", "Goes down"],
      },
      focus: {
        title: "You focus, I'll read.",
        text: "Set the time and I get my book. Notifications go quiet and news that can wait, waits. I also do countdowns, stopwatches and alarms, even one for every weekday morning.",
        note: "If you like, I remind you of breaks too. I only notice that nobody touches the computer, never what you type.",
        choices: ["Focus", "Break", "Alarm"],
      },
      music: {
        title: "Ooh, turn it up!",
        text: "Whatever plays on your computer hangs on a card below me: pause, skip, jump ten seconds, or turn down only the app that plays.",
        note: "What you listen to stays between us. I never write it down, and I don't tell Claude either.",
      },
      chat: {
        title: "Shall we talk?",
        text: "Claude helps me answer. If you allow it, I do more than talk:",
        points: ["Sets alarms and countdowns", "Opens your apps", "Looks things up on the web", "Converts currencies", "Skips songs", "Locks the screen", "Takes a screenshot", "Turns volume and brightness"],
        note: "The answers here are prepared. In the app I only chat once you add your own Claude API key. Answers are billed to your API account, not to a Claude subscription, and I stop at the budget you set.",
      },
    },
    more: {
      title: "And what else can I do?",
      text: "A lot, for someone this small.",
      cards: {
        edge: ["I live behind the edge", "Touch it with the pointer and I come out. Send me back and I hide."],
        who: ["I know who it was", "I show which apps use the most processor, memory or graphics card."],
        alerts: ["I speak up in time", "Battery nearly empty, memory full, disk running out of room."],
        web: ["I look it up", "Allow it and ask me: I search the web and show you where I looked."],
        does: ["I lend a hand", "Lock, volume, brightness, screenshot, Do Not Disturb. Only if you allow it, and only when you ask."],
        memory: ["I remember you", "If you like, I take notes in our chats. You can read and delete every one."],
        personality: ["You choose who I am", "Humor, warmth, curiosity, seriousness: as much of each as you like."],
        breaks: ["I stretch with you", "If you like, I ask for a break after a long time without one."],
        carry: ["Pick me up", "Grab me and carry me along the edge. I'll dangle a little."],
        order: ["Your panel, your order", "Move what matters to the top and hide the rest."],
        tips: ["I share my tricks", "When all is calm, I tell you something you may not know about me."],
        start: ["I wake up with you", "I start with the computer, have an icon in the system tray and speak English and Turkish."],
      },
    },
    pastimes: {
      title: "What I do when nobody needs me",
      text: "I don't just sit there. How much I play is up to you.",
      names: {
        painting: "I paint", kite: "I fly my kite", game: "One more level", rope: "I skip rope", snow_peeko: "I build a me", cocoa: "Cocoa break",
        ball: "I play ball", ukulele: "I know one song", blocks_fall: "I build towers", bubbles: "I blow bubbles", plane: "I'm a pilot", somersault: "I practise",
      },
    },
    garden: {
      title: "We grow something together.",
      text: "I water my plant while we spend our days. The sea brings me shells the first time I'm out each day, and I find more when you see me water it, most of all when it blooms.",
      note: "Shells buy things to wear. Money can't buy shells, and you never lose them.",
      stages: ["Seed", "Leaves", "Taller", "Bud", "Bloom"],
      shells: "Shells",
      prices: "In the showcase",
    },
    wardrobe: {
      title: "What suits me?",
      text: "Pick a color and the whole sea changes with me. One thing for my head, one for my face, one for my neck.",
      colour: "Color",
      head: "On my head",
      face: "On my face",
      neck: "Around my neck",
    },
    privacy: {
      title: "I ask before I go online.",
      text: "Down here it's quiet, and most of the time I just doze. This is how I treat what's yours:",
      points: [
        "Agents, weather, rates, chat, web search, music, notes, break reminders and everything I may do on your computer: all of it is off until you turn it on.",
        "Your API key stays in your system's password store.",
        "If I take notes about you, they stay in a file only you can read. They go to Claude only when we chat, and you can delete all of them.",
        "Claude never learns which apps you have or what you listen to.",
      ],
    },
    end: {
      title: "I'm almost out.",
      text: "I come to Linux with KDE Plasma first. I'm built for Windows and macOS too, but nobody has tried me there yet, and some of my tricks only work on Linux for now.",
      soon: "Coming soon",
      download: "Get Peekoro",
      top: "Back to the surface",
    },
    chat: {
      ask: "Go on, ask me something:",
      asks: [
        { text: app("en", "page-hint_computer"), answer: "CPU at 7%, 48°C. Even the fans are bored.", act: "calm-look" },
        { text: app("en", "page-hint_act"), answer: "Watch this!", act: "calm-somersault" },
        { text: "Wake me at 7 tomorrow", answer: "7:00 it is. I'll be up before you.", act: "calm-jump" },
        { text: "Play me something!", answer: "I know exactly one song.", act: "calm-ukulele" },
        { text: "Do you like me?", answer: "I came out of the wall for you.", act: "calm-love" },
      ],
    },
    tracks: [["Gills in the Moonlight", "The Axolotls"], ["Slow Bubbles", "Coral & Friends"], ["Behind the Edge", "Peeko feat. Robot Fish"]],
    menu: {
      computer: "Computer", agents: "Agents", weather: "Weather", rates: "Rates", focus: "Time and focus", music: "Music", chat: "Chat",
      more: "More", pastimes: "Pastimes", garden: "Plant and shells", wardrobe: "Wardrobe", privacy: "Privacy",
    },
    controls: { still: "Hold still", lively: "Move again", dark: "Dark", light: "Light", language: "Türkçe", skip: "Skip to the content", menu: "Parts of the page", parts: "Menu" },
    footer: "Numbers, weather and songs here are examples. No cookies and no tracking on this page.",
    peeko: {
      name: "Peeko",
      hello: "Hi! I'm Peeko. I live here.",
      live: "What Peeko says",
      pet: "Click Peeko",
      edge: "Call Peeko out from the edge",
      sample: "Example",
      end: "See you at the edge!",
      edgeLines: ["You found me!", "This is where I live.", "Psst. Try the pirate hat.", "I'm watching. Go on.", "Click me too often and I get dizzy."],
    },
    player: { play: "Play", pause: "Pause", next: "Next song", back: "Previous song" },
  },
  tr: {
    title: "Peekoro: ekranının kenarında yaşayan aksolotl",
    description:
      "Peeko; bilgisayarına, AI agent'larına, havaya ve kurlara göz kulak olan, süreni tutan, müziğini yöneten ve seninle sohbet eden bir masaüstü evcil hayvanı.",
    hero: {
      title: "Ekranının kenarında biri yaşıyor.",
      text: "Ben Peeko, bir aksolotlum. Bilgisayarına, AI agent'larına, havaya ve zamanına göz kulak olurum. Söyleyecek bir şeyim yoksa kenarın arkasında kendi işime bakarım.",
      tour: "Benimle dal",
      dress: "Beni giydir",
      soon: "Yakında, önce KDE Plasma kullanan Linux'larda",
    },
    rooms: {
      computer: {
        title: "Sıcağı ilk ben hissederim.",
        text: "İşlemci, ekran kartı, bellek, disk, pil, ağ ve fanlar: Hepsine bakarım. İşlemci fazla ısınınca ben kızarırım, kenardan bakıp onu en çok kimin çalıştırdığını söylerim.",
        note: "Bunun için internete çıkmam.",
        choices: ["Ortalık sakin", "Beni ısıt"],
      },
      agents: {
        title: "Onlar çalışır, ben gözlerim.",
        text: "Claude Code çalışırken çevremde bir robot balık yüzer. Senden cevap bekliyorsa camı tıklatır, işi bitince kafama konar. Kâsesindeki yem, kalan limitin.",
        note: "Bilgisayarındaki oturumlara bakarım. Hiçbirini saklamam, bir yere göndermem.",
        choices: ["Çalışıyor", "Seni bekliyor", "Bitti", "Limitler"],
      },
      weather: {
        title: "Şemsiyem hazır.",
        text: "Şehrini söyle; yağmuru, karı, fırtınayı en fazla iki saat önceden haber vereyim. Önümüzdeki saatler ve bütün hafta panelimde.",
        note: "Yalnızca yazdığın şehrin adını ve konumunu gönderirim.",
        choices: ["Yağmur", "Kar", "Güneş"],
      },
      rates: {
        title: "Yazı mı, tura mı?",
        text: "Döviz, altın ya da birkaç coin: En çok beş tane seç. Biri bir günde epey oynarsa çıkıp söylerim. Ne yapacağın sana kalmış.",
        note: "Bunlar günlük referans kurlar, canlı değiller.",
        choices: ["Yazı tura", "Çıkıyor", "Düşüyor"],
      },
      focus: {
        title: "Sen odaklan, ben okurum.",
        text: "Süreyi kur, ben de kitabımı alayım. Bildirimler susar, bekleyebilecek haberler bekler. Geri sayım, kronometre ve alarm da bende. Hafta içi her sabah çalanı bile var.",
        note: "İstersen molayı da hatırlatırım. Yalnızca bilgisayara kimsenin dokunmadığını fark ederim, ne yazdığını bilmem.",
        choices: ["Odak", "Mola", "Alarm"],
      },
      music: {
        title: "Oo, sesini aç biraz!",
        text: "Bilgisayarında ne çalıyorsa altımdaki kartta durur. Duraklat, şarkıyı geç, on saniye atla ya da yalnızca çalan uygulamanın sesini kıs.",
        note: "Ne dinlediğin aramızda kalır. Bir yere yazmam, Claude'a da söylemem.",
      },
      chat: {
        title: "Konuşalım mı?",
        text: "Cevap verirken Claude'dan yardım alırım. İzin verirsen elimden başka işler de gelir:",
        points: ["Alarm ve geri sayım kurarım", "Uygulama açarım", "Web'de ararım", "Döviz çeviririm", "Şarkı geçerim", "Ekranı kilitlerim", "Ekran görüntüsü alırım", "Sesi ve parlaklığı ayarlarım"],
        note: "Buradaki cevaplar hazır. Uygulamada sohbet, kendi Claude API anahtarını ekleyince açılır. Ücreti API hesabından düşer, Claude aboneliğinden değil. Belirlediğin bütçede dururum.",
      },
    },
    more: {
      title: "Daha neler yaparım?",
      text: "Bu boya göre epey şey.",
      cards: {
        edge: ["Kenarın arkasında yaşarım", "Fareyle dokun, çıkayım. Geri gönder, saklanayım."],
        who: ["Kimin yaptığını bilirim", "İşlemciyi, belleği ya da ekran kartını en çok kim kullanıyor, gösteririm."],
        alerts: ["Vaktinde söylerim", "Pil bitiyor, bellek doldu, diskte yer kalmadı."],
        web: ["Senin için bakarım", "İzin ver ve sor, web'de arayayım. Nereye baktığımı da gösteririm."],
        does: ["Elim işe yatkındır", "Kilit, ses, parlaklık, ekran görüntüsü, Rahatsız Etme. Yalnızca izin verdiysen ve sen isteyince."],
        memory: ["Seni hatırlarım", "İstersen sohbet ederken not alırım. Hepsini okuyup silebilirsin."],
        personality: ["Huyumu sen seçersin", "Mizah, sıcaklık, merak, ciddiyet: Hangisinden ne kadar istersen."],
        breaks: ["Seninle gerinirim", "İstersen, uzun süre ara vermeyince mola hatırlatırım."],
        carry: ["Beni taşıyabilirsin", "Tut, kenar boyunca istediğin yere götür. Biraz sallanırım."],
        order: ["Panel senin, düzen senin", "Önemli olanı üste al, gerisini gizle."],
        tips: ["Numaralarımı anlatırım", "Ortalık sakinken hakkımda bilmediğin bir şey söylerim."],
        start: ["Seninle uyanırım", "Bilgisayarla birlikte açılırım, sistem tepsisinde simgem var. Türkçe de konuşurum, İngilizce de."],
      },
    },
    pastimes: {
      title: "Kimse beni çağırmazken",
      text: "Öylece oturmam. Ne kadar oynayacağıma sen karar verirsin.",
      names: {
        painting: "Resim yaparım", kite: "Uçurtma uçururum", game: "Son bir bölüm daha", rope: "İp atlarım", snow_peeko: "Kardan ben yaparım", cocoa: "Kakao molası",
        ball: "Top oynarım", ukulele: "Tek şarkım bu", blocks_fall: "Kule dikerim", bubbles: "Baloncuk üflerim", plane: "Pilot olurum", somersault: "Takla çalışırım",
      },
    },
    garden: {
      title: "Birlikte bir şey büyütürüz.",
      text: "Günlerimiz geçerken çiçeğimi sularım. Her gün ilk çıkışımda deniz bana kabuk getirir. Beni çiçeğimi sularken görürsen daha çok bulurum, en çok da çiçek açınca.",
      note: "Kabuklarla giyecek alırız. Kabuk parayla alınmaz, kaybolmaz da.",
      stages: ["Tohum", "Yaprak", "Uzuyor", "Tomurcuk", "Çiçek"],
      shells: "Kabuk",
      prices: "Vitrinde",
    },
    wardrobe: {
      title: "Bana ne yakışır?",
      text: "Bir renk seç, bütün deniz benimle değişsin. Başıma, yüzüme, boynuma birer şey takarım.",
      colour: "Renk",
      head: "Başımda",
      face: "Yüzümde",
      neck: "Boynumda",
    },
    privacy: {
      title: "Sormadan internete çıkmam.",
      text: "Burası sessiz, çoğu zaman uyuklarım. Sana ait olanlara da şöyle davranırım:",
      points: [
        "Agent'lar, hava, kurlar, sohbet, web araması, müzik, notlar, mola hatırlatması ve bilgisayarında yapabildiklerim: Hepsi sen açana kadar kapalı.",
        "API anahtarın sisteminin parola kasasında durur.",
        "Hakkında aldığım notlar yalnızca senin okuyabildiğin bir dosyada durur. Claude'a yalnızca sohbet ederken giderler, hepsini silebilirsin.",
        "Claude hangi uygulamaların olduğunu ve ne dinlediğini öğrenmez.",
      ],
    },
    end: {
      title: "Çıkmama az kaldı.",
      text: "Önce KDE Plasma kullanan Linux'lara geliyorum. Windows ve macOS için de derleniyorum ama orada beni henüz kimse denemedi. Bazı numaralarım da şimdilik yalnızca Linux'ta.",
      soon: "Yakında",
      download: "Peekoro'yu indir",
      top: "Yüzeye dön",
    },
    chat: {
      ask: "Hadi, bir şey sor:",
      asks: [
        { text: app("tr", "page-hint_computer"), answer: "CPU %7, 48°C. Fanların bile canı sıkılıyor.", act: "calm-look" },
        { text: app("tr", "page-hint_act"), answer: "İzle şimdi!", act: "calm-somersault" },
        { text: "Yarın 7'de uyandır", answer: "Kurdum, 07:00. Ben senden önce kalkarım.", act: "calm-jump" },
        { text: "Bana bir şey çal!", answer: "Tek bir şarkı biliyorum.", act: "calm-ukulele" },
        { text: "Beni seviyor musun?", answer: "Senin için duvardan çıktım ya.", act: "calm-love" },
      ],
    },
    tracks: [["Solungaçta Mehtap", "Aksolotllar"], ["Ağır Baloncuklar", "Mercan ve Dostları"], ["Kenarın Arkası", "Peeko feat. Robot Balık"]],
    menu: {
      computer: "Bilgisayar", agents: "Agent'lar", weather: "Hava", rates: "Kurlar", focus: "Zaman ve odak", music: "Müzik", chat: "Sohbet",
      more: "Dahası", pastimes: "Boş zamanlar", garden: "Çiçek ve kabuklar", wardrobe: "Gardırop", privacy: "Gizlilik",
    },
    controls: { still: "Kıpırdama", lively: "Kıpırda", dark: "Koyu", light: "Açık", language: "English", skip: "İçeriğe geç", menu: "Sayfanın bölümleri", parts: "Menü" },
    footer: "Buradaki sayılar, hava ve şarkılar örnek. Bu sayfada çerez ve izleme yok.",
    peeko: {
      name: "Peeko",
      hello: "Selam! Ben Peeko. Burada yaşıyorum.",
      live: "Peeko'nun söyledikleri",
      pet: "Peeko'ya tıkla",
      edge: "Peeko'yu kenardan çağır",
      sample: "Örnek",
      end: "Kenarda görüşürüz!",
      edgeLines: ["Buldun beni!", "Ben burada yaşıyorum.", "Şşt. Korsan şapkasını dene.", "Buradayım, sen gez.", "Bana çok tıklarsan başım döner."],
    },
    player: { play: "Çal", pause: "Duraklat", next: "Sonraki şarkı", back: "Önceki şarkı" },
  },
}; // prettier-ignore
