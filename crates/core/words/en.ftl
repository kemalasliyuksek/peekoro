### Everything Peeko says and shows, in English. How to add a language: CLAUDE.md.
###
### Peeko is an axolotl that lives at the edge of the screen: friendly, a little cheeky, never
### human. Its words may be other ones in every language, as long as they mean the same and sound
### like Peeko. Where .a, .b and so on stand below each other, Peeko picks one of them, and there
### may be more or fewer than here. What starts with $ is filled in.

# How numbers are written: 1,234.56
decimal = .
thousands = ,
price = { $n }
amount = { $n } { $unit }
percent = { $n }%
degrees = { $n }°C
# $sign is + or - or nothing
change = { $sign }{ $n }%
number = { $n }
unit-kb = KB/s
unit-mb = MB/s
unit-gb = GB/s
size-gb = { $n } GB
size-tb = { $n } TB
date = { $month ->
    [1] { $day } Jan
    [2] { $day } Feb
    [3] { $day } Mar
    [4] { $day } Apr
    [5] { $day } May
    [6] { $day } Jun
    [7] { $day } Jul
    [8] { $day } Aug
    [9] { $day } Sep
    [10] { $day } Oct
    [11] { $day } Nov
   *[12] { $day } Dec
}

## While Peeko does something. At most 24 characters.

act-giggle =
    .a = Hehe. That tickles.
    .b = Stop it. No, don't.
act-love =
    .a = Aww. I like you too.
    .b = That's nice. Go on.
act-jump =
    .a = Wheee!
    .b = Did you see that?
act-wave =
    .a = Hi there!
    .b = Hello again.
act-surprise =
    .a = Eek! Oh, it's you.
    .b = You startled me.
# After too many clicks
act-dizzy =
    .a = Everything is spinning.
    .b = Too... many... clicks.
# Runs after its own tail
act-chase =
    .a = Come back here, tail!
    .b = Almost got it.
act-sit =
    .a = Just sitting for a bit.
    .b = Comfy down here.
# Builds a tower of toy blocks
act-blocks =
    .a = Let me build something.
    .b = Blocks! My favourite.
act-blocks-steady = Steady... steady...
act-blocks-falls = Eek!
act-blocks-fell = I meant to do that.
act-blocks-stands = It stands! Look, look!
act-yawn =
    .a = Aaah... excuse me.
    .b = Is it late already?
act-doze = Just resting my eyes.
act-snore = Zzz...
act-dream =
    .a = Mmm... little fish...
    .b = Zzz... blub... zzz...
act-wake =
    .a = Huh? I wasn't asleep.
    .b = Mmh. Five more minutes.
act-rain =
    .a = Umbrella up!
    .b = Not a drop on me.
act-snow =
    .a = Snow! Snow! Snow!
    .b = Achoo! Excuse me.
act-cold =
    .a = Brrr. Scarf weather.
    .b = Chilly out there.
# Wears sunglasses
act-sun =
    .a = Too bright for me.
    .b = How do I look?
# A little robot fish stands for an AI agent
act-work =
    .a = An agent is at work.
    .b = Busy little fish.
act-ask =
    .a = Someone waits for you.
    .b = Knock knock. For you.
act-done =
    .a = All done!
    .b = That one is finished.
# The fish's food bowl stands for the limit of the plan
act-hungry =
    .a = Not much limit left.
    .b = Only a crumb left.
act-fed =
    .a = Fresh limits! Dig in.
    .b = The bowl is full again.
# Tosses a coin. Never a hint at buying or selling.
act-toss =
    .a = Heads or tails?
    .b = Calm rates today.
act-rise =
    .a = A price went up a lot.
    .b = Up goes the coin.
act-sink =
    .a = A price fell a lot.
    .b = Down goes the coin.
# Puts on headphones while something plays, which can also be a film or a talk
act-music =
    .a = La la laaa...
    .b = Ooh, turn it up!
act-stretch =
    .a = Streeetch... ahh!
    .b = Mmm, that's better.
act-shell =
    .a = The sea brought this!
    .b = Ooh, a shell!
act-shell-listen = Listen, that's the sea!
act-shell-keep = This one I'm keeping!

## What Peeko says about the computer, the weather and the settings. At most 48 characters.

say-looking = Let me have a look...
say-low_battery =
    .a = The battery is nearly empty. Got a charger?
    .b = We're running low. Plug us in soon?
say-hot_cpu =
    .a = Phew. The CPU is really hot.
    .b = The CPU is boiling. I'd open a window.
# Who makes it hot, and who is first on the card
say-most-hot = CPU at { $temp }°C. Mostly { $name }.
say-most-cpu = { $name } works the hardest.
say-most-ram = { $name } takes the most room.
say-most-gpu = { $name } keeps the GPU busiest.
say-most-gpu_memory = { $name } takes the most GPU memory.
say-most-nobody = I see no app using the GPU.
say-gpu-asleep = The GPU is asleep. I won't wake it.
say-gpu-unseen = I can't see a GPU here.
say-hot_gpu =
    .a = Phew. The GPU is really hot.
    .b = The GPU is boiling. I prefer cool water.
say-full_ram =
    .a = It's crowded in here. RAM is almost full.
    .b = RAM is almost full. Close something big?
say-busy_cpu =
    .a = The CPU is working hard. I'm just watching.
    .b = Busy CPU. Something big going on?
say-busy_gpu =
    .a = The GPU is working hard. Is it a game?
    .b = Busy GPU. Can I watch too?
# Right after the heat, shaking off the sweat
say-cooled =
    .a = Ahh. Much better.
    .b = Shook it off. Cool again.
break-ask =
    .a = Shall we stretch a little?
    .b = How about a little break?
break-again =
    .a = Still here? Come on, stretch with me.
    .b = That break is still waiting.
break-back =
    .a = Welcome back!
    .b = There you are again! Good break?
say-calm =
    .a = All calm here.
    .b = Nice and quiet. I like it.
    .c = Everything's fine. I checked.
    .d = Smooth waters today.
    .e = Nothing to worry about.

say-snow-now = Snow any minute now. Look outside!
say-snow-soon = Snow within the hour. Warm socks?
say-snow-later = Snow in an hour or two. Warm socks?
say-storm-now = A storm any minute now. Stay in?
say-storm-soon = A storm within the hour. Stay in?
say-storm-later = A storm in an hour or two. Stay in?
say-rain-now = Rain any minute now. Umbrella?
say-rain-soon = Rain within the hour. Umbrella?
say-rain-later = Rain in an hour or two. Umbrella?

say-asking = What should I change?
say-not_saved = I couldn't save that.

## News about AI agents. $name is a folder of up to 20 characters. At most 48 characters.

say-waits = { $name } waits for your answer.
say-done = { $name } is done. Come and see!
# $limit is "session", "week", the same of Gemini or something else, which $name then
# says in up to 14 characters
say-limit-low = { $limit ->
    [session] Careful, the 5-hour limit is { $percent }% used.
    [week] Careful, the weekly limit is { $percent }% used.
    [gemini_session] Careful, the 5-hour Gemini limit is { $percent }% used.
    [gemini_week] Careful, the weekly Gemini limit is { $percent }% used.
   *[other] Careful, the { $name } limit is { $percent }% used.
}
say-limit-anew = { $limit ->
    [session] Dig in, the 5-hour limit starts anew!
    [week] Dig in, the weekly limit starts anew!
    [gemini_session] Dig in, the 5-hour Gemini limit starts anew!
    [gemini_week] Dig in, the weekly Gemini limit starts anew!
   *[other] Dig in, the { $name } limit starts anew!
}

# News about the disk. At most 48 characters.
say-disk = The disk is almost full, only { $room } left.

## News about exchange rates. Two lines of at most 26 characters each. They are daily reference
## rates, not live ones: only what happened, never what to do about it.

say-rate-rose =
    { $name } rose { $change }% in a day.
    It costs { $price } { $home }.
say-rate-fell =
    { $name } fell { $change }% in a day.
    It costs { $price } { $home }.
say-gold-rose =
    Gold rose { $change }% in a day.
    A gram costs { $price } { $home }.
say-gold-fell =
    Gold fell { $change }% in a day.
    A gram costs { $price } { $home }.

## When Peeko cannot answer in a chat. At most 48 characters.

# The key of the user's own account with Claude
say-chat-no_key = I need a key before we can talk.
say-chat-no_wallet = I can't get at the system's password store.
say-chat-bad_key = That key doesn't open anything. Got another?
say-chat-no_credit = The Claude account has no credit left.
say-chat-too_fast = Questions are piling up. Give me a minute.
say-chat-offline = I can't get through. Is the internet there?
say-chat-busy = Claude is swamped. Try again in a bit?
say-chat-no_web = Web search is off in the Claude account.
say-chat-refused = I'd rather not answer that one.
say-chat-lost = I lost my train of thought. Once more?
# When Claude forgets to say the result, and when there is no rate for it
say-converted = { $given } = { $result }
say-no_conversion = I have no rate for that right now.
say-chat-spent = That was this month's budget. Raise it?

# Apps that the user asks for in a chat
say-app-opening = Opening { $names }.
say-app-which = More than one fits. Which one?
say-app-several = Which one? { $names }
say-app-more = and { $n } more
say-app-unknown = I can't find { $name } here.
say-app-too_many = That's a lot. { $n } at a time, please.
say-app-none_open = I see no open windows.
say-app-unseen = I can't see here what is open.
say-app-off = Apps are switched off in my settings.
say-app-failed = { $name } did not open.
say-app-gone = { $name } is closed by now.
say-web-off = Looking on the web is off in my settings.
say-web-alone = One at a time. Ask me to look it up next.
say-music-off = Music is switched off in my settings.
say-music-nothing = I can't find anything that plays.
say-music-cannot = The app that plays won't let me.
say-music-volume = I can't reach its volume right now.
say-music-many = Slow down! { $n } at a time at most.
say-wear-missing = Not mine yet: { $name }.
say-computer-off = Your computer is off limits in my settings.
say-computer-cannot = I can't do that on this computer.
say-computer-not_mine = I didn't turn on Do Not Disturb.
computer-quiet = You asked Peeko for it
computer-focus = You focus with Peeko

say-chat-hello = I'm here. What's up?
say-chat-thinking = Let me think...
say-chat-searching = Looking on the web...
# On the page with its notes about the user: may it take any, there are some that it does not use,
# there are none, there are some
say-memory-ask = Shall I remember you?
say-memory-kept = Kept, but not sent.
say-memory-empty = My head is empty.
say-memory-some = Here's what I know.

## Countdowns, alarms and stopwatches. $name is what the user calls it, with up to 20 characters.
## At most 48 characters.

# When one ends
say-rings-countdown = Time's up after { $length }!
say-rings-countdown_named = Time's up! { $name }, please.
say-rings-alarm = It's { $time }! Your alarm rings.
say-rings-alarm_named = It's { $time }! { $name }.
say-rings-focus = The focus is over. Well done!
# While Peekoro was closed or the computer asleep
say-rings-countdown_missed = The countdown ended at { $time }. I was away.
say-rings-alarm_missed = I missed the alarm at { $time }. I was away.
say-rings-focus_missed = The focus ended at { $time }. I was away.
# When one cannot be set
say-timer-full = I can only hold { $n } at once. Delete one?
say-timer-many_repeats = { $n } repeating alarms at most. Delete one?
say-timer-past = That time is already over.
say-timer-long = That's too long. I count up to 24 hours.
say-timer-far = That's too far away. A year at most.
say-timer-long_focus = A focus lasts { $hours } hours at most.
say-timer-focusing = We are focusing already.
say-timer-unknown = Hm, that doesn't work. Say it another way?

# In the settings, below the budget
note-spent = About { $dollars } dollars so far this month

# The cards. The names have room for about 18 characters, the lines for about 20.
note-countdown = Countdown
note-alarm = Alarm
note-stopwatch = Stopwatch
note-focus = Focus
note-paused = paused
note-lap = lap { $lap } · { $time }
note-alarm_today = today, { $left }
note-alarm_tomorrow = tomorrow, { $left }
note-alarm_later = in { $days } days
note-minutes = { $minutes } min
# How long a countdown was that has just ended
note-for_seconds = { $seconds ->
    [one] { $seconds } second
   *[other] { $seconds } seconds
}
note-for_minutes = { $minutes ->
    [one] { $minutes } minute
   *[other] { $minutes } minutes
}
note-for_both = { $minutes ->
    [one] { $minutes } minute
   *[other] { $minutes } minutes
} { $seconds ->
    [one] { $seconds } second
   *[other] { $seconds } seconds
}
note-hours = { $hours } h
note-hours_minutes = { $hours } h { $minutes } min

## Small lines on the pages

note-no_sessions = No session is open.
note-resting = { $idle ->
    [one] One session, resting.
   *[other] { $idle } sessions, all resting.
}
# Below a list of the busy ones
note-and_idle = and { $idle } resting
note-and_busy = and { $busy } more busy
note-and_both = and { $busy } more busy, { $idle } resting
note-no_claude = I can't find Claude Code.
# These stand beside the word Gemini
note-no_antigravity = I can't find Antigravity.
note-antigravity_silent = Antigravity won't tell me.
note-asking = Asking around...
# "data by Frankfurter" follows
note-rates = In { $home } on { $date },
# Coins are a day behind the others
note-rates_coins = In { $home }, { $date }, coins { $coins },
note-no_rates = I can't ask right now.
note-searching = Searching...
note-unknown_place = I don't know that place.
note-no_search = I can't look it up right now.

outside = { $temp }°C, { $sky }
outside-feels = { $temp }°C, { $sky }, feels { $feels }°
sky-clear = clear
sky-cloudy = cloudy
sky-fog = foggy
sky-rain = rainy
sky-snow = snowy
sky-storm = stormy
# Next to the temperature, below the name of the city
sky-feels = { $sky }, feels { $feels }°

## On the weather page. Name and value share half a row: about 20 characters.

fact-wind = Wind
fact-kmh = { $n } km/h
fact-humidity = Humidity
fact-sunrise = Sunrise
fact-sunset = Sunset
fact-rain = Rain or snow
fact-mm = { $n } mm
fact-uv = UV
fact-uv_low = { $n }, low
fact-uv_moderate = { $n }, moderate
fact-uv_high = { $n }, high
fact-uv_higher = { $n }, very high
fact-uv_extreme = { $n }, extreme

## Names in front of a row: as short as "Battery"

limit-session = 5 hours
limit-week = Week
money-gold = Gold 1 g

## The settings. The names have room for about 18 characters, the values for about 13.

set-closing = Close the bubble with
set-position = My place
set-energy = Energy
set-sleep = Fall asleep after
set-language = Language
set-shows_heat = Tell me when it gets hot
set-cpu_limit = CPU is hot at
set-gpu_limit = GPU is hot at
set-shows_rain = Tell me before it rains
set-watches_claude = Watch Claude Code
set-watches_gemini = Watch the Gemini limits
set-tells_waiting = An agent waits
set-tells_limits = A limit changes
set-tells_done = A job is done
set-rates_in = Your currency
set-first_rate = First
set-second_rate = Second
set-third_rate = Third
set-fourth_rate = Fourth
set-fifth_rate = Fifth
set-tells_rates = Tell me about big changes
set-chats = Chat with Claude
# How Peeko is in a chat
set-smarts = Smarts
set-humor = Humor
set-seriousness = Seriousness
set-warmth = Warmth
set-curiosity = Curiosity
set-remembers = Remember me
set-theme = Appearance
set-tips = Tips
set-sounds = Sound
set-budget = Budget a month
set-opens_apps = Open and list apps
set-searches_web = Look on the web
set-controls_computer = Control the computer
set-colour = Color
set-shows_music = Show what is playing
set-breaks = Remind me of breaks
set-focus_quiet = Quiet while I focus
set-focus_waiting = An agent may interrupt
set-plays_hidden = Play at the edge
set-opens_with = Open the panel with
set-wears_head = On my head
set-wears_face = On my face
set-wears_neck = Around my neck

value-button = the button
value-outside = a click elsewhere
value-calm = calm
value-normal = normal
value-playful = playful
value-soon = 5 min
value-late = 15 min
value-never = never
value-off = off
value-when_out = when I'm out
value-by_itself = on my own too
value-system = system
value-short = 30 s
value-medium = 2 min
value-long = 5 min
value-yes = yes
value-no = no
value-top = top
value-bottom = bottom
value-nothing = nothing
value-no_currency = no currency
value-big_change = 2% a day
value-as_system = as the system
value-light = light
value-dark = dark
value-rose = pink
value-lavender = lavender
value-golden = gold
value-mint = mint
value-ocean = ocean
value-coal = coal
value-no_limit = no limit
value-budget = { $n } dollars
value-minutes = { $n } min
value-last = the last tab
value-beanie = beanie
value-straw_hat = straw hat
value-crown = crown
value-flower = daisy
value-glasses = glasses
value-monocle = monocle
value-scarf = scarf
value-bow_tie = bow tie
value-starfish = starfish
value-sailor_cap = sailor's cap
value-pirate_hat = pirate hat
value-goggles = swimming goggles
value-necklace = shell necklace
value-garland = garland

## Fixed texts of the bubble

# The language of times and days of the week, with a 24-hour clock
page-locale = en_GB
page-percent = { $n }%
page-battery = Battery
page-disk = Disk
# The panel has room for about 7 letters here
page-network = Net
page-fans = Fans
page-rpm = rpm
page-today = Today
page-asleep = asleep
page-waits = waits for you
page-works = working
page-graph_about = The last 7 days, and the change since the day before.
page-nothing_here = Nothing to show here.
page-graph_only = Last 7 days.
page-change_only = Change from the day before.
# In the middle of a line. A link follows.
page-data_by = data by

# The chat
page-chat = Chat
page-write = Write to Peeko
page-send = Send
# Questions to begin with. They are sent as they stand here.
page-hint_computer = How is my computer?
page-hint_act = Do a flip!
page-retry = Try again
page-add_key = Add a key
page-new_key = Change the key
page-more_budget_now = Change the budget
page-key_about = I talk with an API key from your Claude account. Every answer costs that account a little. The key stays in your system's password store.

# Next to an answer that has added or deleted a note
page-noted = noted
page-forgotten = forgotten

# On the cards of countdowns, alarms and stopwatches. The first four are buttons with little room.
page-add_minute = +1 min
page-apps_open = Open apps
page-apps_which = Which one?
page-web_sources = Where I looked
page-use_cpu = Who uses the CPU
page-use_ram = Who uses the memory
page-use_gpu = Who uses the GPU
page-use_igpu = Who uses the iGPU
# Below the ones who use a GPU: the system hides some from Peeko
use-unseen = The desktop may be missing
# In place of the ones who use something: before it is known, and if there are none
use-looking = Let me look…
use-nobody = No app is using it
# What runs in a login without a desktop
use-session = Login session
# Parts of the system, by what they are for
use-firewall = Firewall
use-profiles = Power profiles
use-permissions = App permissions
use-authorization = Authorization
use-sound = Sound
use-messages = Messages between apps
use-network = Network
use-power = Battery and power
use-nvidia = NVIDIA power control
use-asus = ASUS hardware
use-printers = Printers
use-colors = Color profiles
use-disks = Disks
use-cards = Smart cards
use-accessibility = Accessibility
use-push = Push notifications
use-megabytes = { $n } MB
use-gigabytes = { $n } GB
page-snooze = +5 min
page-done = OK
page-lap = Lap
page-undo = Undo
page-deleted = deleted
page-pause = Pause
page-next = Next
page-previous = Previous
page-ten_back = 10 seconds back
page-ten_ahead = 10 seconds ahead
page-mute = Mute
page-unmute = Unmute
page-volume = Volume
page-track_place = Place in the track
page-live = Live
page-resume = Go on
page-delete = Delete
# On the page with the tools. The buttons have room for 8 characters.
page-tools = Tools
# How Qt writes the date: d the day, MMMM the month, dddd the day of the week
page-date = dddd, d MMMM
page-focus = Focus
page-countdown = Countdown
page-alarm = Alarm
page-stopwatch = Stopwatch
page-alarm_hour = Hour of the alarm
page-alarm_minute = Minute of the alarm
page-start = Start
page-set_alarm = Set
page-focus_end = End
page-today_alarm = today
page-tomorrow = tomorrow
page-minutes = min
page-days = days
page-daily = every day
page-weekdays = weekdays
page-weekend = weekends
page-alarms_full = Three of these are all I can hold. Delete one first.
page-tools_full = Four cards are all I can hold. Delete one first.
# When it is over
page-focus_more = 5 more min
page-focus_break = Break

# Tabs
page-computer = Computer
page-agents = Agents
page-rates = Rates

# Read out by screen readers
page-close = Close
page-minimize = Minimize
page-maximize = Maximize
page-restore = Restore
page-settings = Settings
page-back = Back

# Below the quick settings in the bubble. It opens the window.
page-all_settings = Open all settings

## The window: its sections, what Peeko says in each, and what is behind it

page-general = General
page-group_watch = What I watch
page-group_talk = Talk to me
page-line_general = Change whatever you like.
page-about_general = I spend most of my time behind the edge. Touch it with the pointer and I come out.
page-panel = Panel
page-line_panel = My panel, your order.
page-tabs = Tabs
page-tab_off = off
page-more_opens_with = It opens with the computer when the tab you chose is off, or when the last one was the weather.
page-about_panel = Choose what stands on each page of my panel and in which order. I still watch what you hide, and tell you when it gets hot.
page-piece_cpu = Processor (CPU)
page-piece_igpu = Integrated graphics (iGPU)
page-piece_gpu = Graphics card (GPU)
page-piece_ram = Memory (RAM)
page-piece_disk = Disk, with what is free
page-piece_network = Network
page-piece_sessions = Sessions
page-piece_limits = Claude's limits
page-piece_gemini = Gemini limits
page-piece_graph = Graph of the last 7 days
page-piece_change = Change from the day before
page-piece_hours = The next hours
page-piece_facts = Details
page-piece_days = The week
page-piece_clock = Clock and date
page-piece_repeats = Alarms that come again
page-move_up = Move up: %1
page-move_down = Move down: %1
page-more_sides = The upper one stands to the left of the price, the lower one to the right.
page-more_panel = What your computer does not have stays off the panel. Agents, rates and the weather are here once you turn them on.
page-wardrobe = Wardrobe
page-line_wardrobe = What suits me?
page-about_wardrobe = One for my head, one for my face, one for my neck. I put on what you pick at once.
page-more_wardrobe = Sometimes I need the spot myself, for headphones or a warm scarf. Then I take yours off for a while.
page-showcase = Showcase
page-try_on = Pick something and I'll try it on.
page-shall_we = Shall we take it?
page-too_few = Not enough shells yet: { $n } more to go.
page-buy = Buy
page-yours = yours
page-shells = Shells: { $n }
page-no_shells = I can't get at my shells right now, so nothing can be bought.
page-more_showcase = The sea brings me shells the first time I'm out each day. I find more when you see me water my plant, and most when it blooms. Miss a day and I still keep them all.
page-line_computer = I tell you when something gets hot.
page-about_computer = I look at the processor, the graphics card, the fans, how full the disk is and how much goes over the network, never at what. None of it needs the internet.
page-line_weather = My umbrella is ready.
page-about_weather = I ask for the weather on the internet. All I send is the city you write and where it is. In a chat you can ask me about the next two weeks.
page-line_agents = They work, I watch.
page-about_agents = I look at Claude's sessions, its limits and whether its last reply is a question. I keep and send none of it.
page-line_rates = Heads or tails?
page-about_rates = I ask for reference rates on the internet, for some coins too. They come once a day and are never live. Shops, banks and exchanges ask other prices. In a chat I convert money for you.
page-line_chat = Shall we talk?
page-about_chat = What you write, the time, how your computer is doing, the weather, the rates and your alarms and timers go to Claude. So do my notes, if I take any. Your Claude account pays for the answers.
page-line_personality = Who should I be in a chat?
page-about_personality = Each trait stands for itself and shows in my next answer.
page-about_memory = I note a few things I learn in a chat. The notes stay on this computer and go to Claude with every question.

# Headings above a group of settings
page-peeko = Peeko
page-app = Application
page-tell_when = When should I tell you?
page-notes = Notes

# The small line below a setting
page-more_position = Along the edge, from top to bottom
page-more_starts_itself = I wait at the edge, nothing opens
page-more_energy = How much I play by myself
page-more_sleep = When I am out and you leave me alone
page-more_tips = When all is calm, every two hours at most
page-more_sounds = When an alarm or a countdown ends
page-more_colour = I change too
page-more_shows_music = On a card below me. I never write it down.
page-more_breaks = After so long without a pause
page-more_focus_quiet = Do Not Disturb is on until the time is over
page-more_focus_waiting = Even while you focus. The rest waits for the end
page-more_plays_hidden = I play while I hide, and read while you focus
page-more_opens_apps = If you ask. Claude never sees the list.
page-more_searches_web = If you ask. A question costs about 5 cents.
page-more_controls_computer = If you ask: lock, volume, brightness, screenshot, Do Not Disturb.
page-more_shows_heat = I look out from the edge when a limit is passed
page-more_limits = Some laptops hold themselves at 93 to 94°C under any load. A higher limit is never reached there.
page-more_shows_rain = When rain or snow is likely within two hours
page-more_tells_waiting = It needs your answer to go on
page-more_watches_gemini = I ask Antigravity, which keeps one empty chat for it
page-more_tells_limits = It runs low or starts anew
page-more_tells_done = If it took at least this long
page-more_rates_in = Without one I never ask for rates
page-more_tells_rates = A rate moved at least 2% in a day, a coin 7%

# Everything else in the window
page-rates_to_show = Rates to show
page-starts_itself = Start with the computer
page-reset_all = Reset the settings
page-reset_about = Your city is deleted too. The key, the notes and the shells stay.
page-reset = Reset
page-reset_sure = Yes, reset
page-delete_sure = Yes, delete
page-cancel = Cancel
page-save = Save
page-city = City
page-write_city = Write a city
page-forget_city = Forget the city
page-key = Claude API key
page-paste_key = Paste it here
page-key_missing = It will stay in your system's password store
page-key_stored = It is in your system's password store
page-key_asking = Looking...
page-forget_key = Delete the key
# A link follows
page-get_key = Get a key at
page-chat_is_off = This is about chatting, which is off.
page-go_to_chat = Go to chat
page-personality = Personality
page-memory = Memory
page-no_notes = No notes yet. When I learn something, I write it here.
page-forget_note = Forget this
page-forget_notes = Forget all
page-weather = Weather
# At the start of a line, a link follows
page-data_by_start = Data by
page-and = and

# The menu of the icon in the system tray
page-tray_open = Open settings
page-tray_call = Call Peeko
page-tray_hide = Hide Peeko
page-tray_focus = Focus
page-tray_minutes = min
page-tray_focus_end = End the focus
page-tray_quit = Quit Peekoro

## Shown instead of Peeko where the desktop cannot keep a window at the edge of the screen

no-edge =
    Peeko can't live on this desktop yet.

    It sits at the edge of the screen, and that takes a desktop that lets it, such as KDE Plasma 6 on Wayland. Plasma 5, GNOME and X11 sessions don't.

    If you have Plasma 6, choose "Plasma (Wayland)" when you log in.

## Tips, for when there is nothing else to say. At most 48 characters.

tip-weather = Tell me your city and I'll warn you about rain.
tip-claude = Using Claude Code? I can keep an eye on it.
tip-rates = I can watch exchange rates too. Pick a currency.
tip-chat = We can talk, if you have a Claude API key.
tip-notes = I can take notes when we chat, if you like.
tip-personality = I can be funnier in chats. See Personality.
tip-startup = I can come along when the computer starts.
tip-position = Am I in the way? Grab me and drag me along.
tip-tray = You can call me from my tray icon too.
tip-energy = Too lively? Turn my energy down in the settings.
tip-dizzy = Don't click me too often. I get dizzy.
tip-dust = We run hot a lot. Dust in the vents, maybe?
tip-surface = We run hot a lot. A hard surface would help.
tip-ram = RAM fills up often. Shall we check the tabs?
tip-battery = The battery runs low often. Dim the screen?
tip-late = It's late. I'll curl up soon.
tip-leg = I can regrow a leg. Don't try this yourself.
tip-brain = I can even regrow parts of my brain.
tip-gills = That's not hair. Those are my gills.
tip-home = In the wild we only live in Mexico City.
tip-name = Axolotls are named after an Aztec god.
tip-young = I never quite grow up. It's called neoteny.
tip-water = I like my water at 16-18°C. Stay cool, you too.
tip-night = I'm nocturnal, really. Days are just for you.
tip-lungs = I have lungs too. Sometimes I gulp some air.
tip-worms = I eat worms. Your cables are safe.
tip-slurp = I don't chew. I open my mouth and slurp.
tip-genes = My genome is ten times as long as yours.
tip-heart = I can even mend my own heart.
tip-skin = I breathe through my skin a little, too.
tip-brown = Most of my wild cousins are dark brown.
tip-peso = I'm on Mexico's 50 peso note. A bit famous.
tip-rare = Few of us are left in the wild. Mind the lakes.
tip-egg = I'd hatch from an egg in about two weeks.
tip-tiger = The tiger salamander is my close relative.
tip-age = We live 10 to 15 years. Most laptops don't.
tip-feel = I can feel the water move when someone's near.
tip-octopus = An octopus has three hearts. I manage with one.
tip-blue = Octopus blood is blue. Mine isn't.
tip-otter = Sea otters hold paws so they don't drift apart.
tip-seahorse = Seahorse dads carry the babies.
tip-jelly = Jellyfish have no brain. They're doing fine.
tip-star = Starfish have seawater instead of blood.
tip-shark = Sharks are older than trees.
tip-clown = Clownfish all start out as males.
tip-moth = In 1947 a real moth got stuck in a computer.
tip-mouse = The first computer mouse was made of wood.
tip-webcam = The first webcam watched a coffee pot.
tip-email = The first email's sender forgot what it said.
tip-penguin = A penguin once nibbled the creator of Linux.
tip-pixels = I'm all pixels. Even my tummy has corners.
tip-hide = Behind the edge? Nothing. I just stand there.
tip-blink = People blink less at screens. Blink with me.
tip-window = Look at something far away. I'll wait here.
tip-clipboard = Meta+V shows everything you copied lately.
tip-emoji = Meta+. opens the emoji. There's an octopus.
tip-overview = Meta+W shows all your windows at once.
tip-tiles = Meta+T lets you draw your own window layout.
tip-desktop = Meta+D clears the view down to the desktop.
tip-half = Meta+Left puts a window on half the screen.
tip-tab = Closed a tab by mistake? Ctrl+Shift+T.
tip-address = Ctrl+L jumps to the browser's address bar.
