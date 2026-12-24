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
percent = { $n }%
degrees = { $n }°C
# $sign is + or - or nothing
change = { $sign }{ $n }%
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

## What Peeko says about the computer, the weather and the settings. At most 48 characters.

say-looking = Let me have a look...
say-low_battery =
    .a = The battery is nearly empty. Got a charger?
    .b = We're running low. Plug us in soon?
say-hot_cpu =
    .a = Phew. The CPU is really hot.
    .b = The CPU is boiling. I'd open a window.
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
# $limit is "session", "week" or something else, which $name then
# says in up to 14 characters
say-limit-low = { $limit ->
    [session] Careful, the 5-hour limit is { $percent }% used.
    [week] Careful, the weekly limit is { $percent }% used.
   *[other] Careful, the { $name } limit is { $percent }% used.
}
say-limit-anew = { $limit ->
    [session] Dig in, the 5-hour limit starts anew!
    [week] Dig in, the weekly limit starts anew!
   *[other] Dig in, the { $name } limit starts anew!
}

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
say-chat-refused = I'd rather not answer that one.
say-chat-lost = I lost my train of thought. Once more?

say-chat-hello = I'm here. What's up?
say-chat-thinking = Let me think...
# On the page with the five traits
say-chat-personality = Who should I be in a chat?
# On the page with its notes about the user: may it take any, there are some that it does not use,
# there are none, there are some
say-memory-ask = Shall I remember you?
say-memory-kept = Kept, but not sent.
say-memory-empty = My head is empty.
say-memory-some = Here's what I know.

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
note-asking = Asking around...
# "data by Frankfurter" follows
note-rates = In { $home } on { $date },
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

## Names in front of a row: as short as "Battery"

limit-session = 5 hours
limit-week = Week
money-gold = Gold 1 g

## The settings. The names have room for about 18 characters, the values for about 13.

set-closing = Close with
set-position = Height
set-energy = Energy
set-sleep = Sleep after
set-language = Language
set-shows_heat = Come out when hot
set-cpu_limit = CPU is hot at
set-gpu_limit = GPU is hot at
set-shows_rain = Come out for rain
set-watches_claude = Watch Claude Code
set-tells_waiting = Tell who waits
set-tells_limits = Tell about limits
set-tells_done = Tell who is done
set-rates_in = Show rates in
set-first_rate = First
set-second_rate = Second
set-third_rate = Third
set-tells_rates = Come out for
set-chats = Chat with Claude
# How Peeko is in a chat
set-smarts = Smarts
set-humor = Humor
set-seriousness = Seriousness
set-warmth = Warmth
set-curiosity = Curiosity
set-remembers = Remember me

value-button = the button
value-outside = any click
value-calm = calm
value-normal = normal
value-playful = playful
value-soon = 5 min
value-late = 15 min
value-never = never
value-system = system
value-short = after 30 s
value-medium = after 2 min
value-long = after 5 min
value-yes = yes
value-no = no
value-top = top
value-bottom = bottom
value-nothing = nothing
value-no_currency = no currency
value-big_change = 2% a day

## Fixed texts of the bubble

# The language of times and days of the week, with a 24-hour clock
page-locale = en_GB
page-percent = { $n }%
page-battery = Battery
page-outside = Outside
page-asleep = asleep
page-waits = waits for you
page-works = working
page-graph_about = The last 7 days, and the change since the day before.
# In the middle of a line. A link follows.
page-data_by = data by
# At the start of a line
page-data_by_start = Data by
page-and = and
page-city = City
page-no_city = Click to choose
page-forget_city = Forget the city
page-agents_about = Shows its open sessions and how much of your plan is used. I also look whether a last reply is a question. I keep and send none of it.
page-rates_about = Daily reference rates of currencies and gold, from central banks. Shops and banks ask other prices.

# The chat
page-chat = Chat
page-you = You:
page-write = Write to Peeko
page-send = Send
# Questions to begin with. They are sent as they stand here.
page-hint_computer = How is my computer?
page-hint_outside = How is it outside?
page-hint_day = What did you do today?
page-retry = Try again
page-add_key = Add a key
page-new_key = Change the key
page-key_about = I talk with an API key from your Claude account. Every answer costs that account a little. The key stays in your system's password store.
page-personality = Personality
page-key = Key
page-paste_key = Click to paste it
page-key_stored = in password store
page-key_asking = Looking...
page-forget_key = Delete key
page-chat_about = What you write, how your computer is doing, the weather and the rates go to Claude. Your account pays for the answers.
# A link follows
page-get_key = Get a key at

# What Peeko remembers about the user
page-memory = Memory
page-memory_about = I note a few things I learn in a chat: your name, what you work on, what you like. The notes stay on this computer and go to Claude with every question. You can delete them here.
page-memory_empty = No notes yet. When I learn something, I write it here. Notes go to Claude with every question.
page-memory_sent = Sent with every question.
page-forget_note = Forget this
page-forget_notes = Forget all
# Next to an answer that has added or deleted a note
page-noted = noted
page-forgotten = forgotten

# Tabs. Those of the settings fill two rows, with room for about 34 characters each.
page-computer = Computer
page-agents = Agents
page-rates = Rates
page-habits = Habits
page-heat = Heat
page-weather = Weather
page-reset = Reset
page-sure = Sure?

# Read out by screen readers
page-close = Close
page-settings = Settings
page-back = Back
