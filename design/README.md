# Peeko character design

Peeko is an axolotl, the pet of Peekoro. It is drawn in Python, pixel by pixel, and this folder is the source of every drawing in the app. [ARTWORK.md](../ARTWORK.md) has the license.

- `poses.py`: 16 poses, 8 colour morphs, and the side-view desk scene kept for later use
- `edge_peek.py`: the opening move, when the mouse reaches the screen edge
- `blocks.py`: sitting down and playing with blocks
- `spin.py`: turning on the spot after its tail
- `weather.py`: umbrella, snow, scarf and sunglasses, and the cloud at the edge
- `agents.py`: the robot fish that stands for AI agents, and the bowl that stands for their limits
- `money.py`: the coin that stands for exchange rates, tossed, on a wave or sinking
- `music.py`: listening with headphones
- `stretch.py`: stretching before a break
- `held.py`: hanging in the user's hand
- `corners.py`: little things at the edge while it hides
- `focus.py`: reading there while the user focuses
- `stage.py`: helpers for acts with props: a timeline of frames, holding, throwing, turning, waving
- `pastimes.py`: bubbles, a paper plane, a butterfly, a sneeze, a ball, a console game, a book, a somersault and a telescope
- `hobbies.py`: painting, a magic hat, a kite, a skipping rope, a ukulele, cocoa, a Peeko of snow, tag with the robot fish and the plant
- `shell.py`: the shell the sea brings, which is also the picture the window counts with
- `items.py`: the same things without Peeko, as the window shows them
- `wear.py`: what Peeko can wear, for each of the four ways it is drawn
- `wardrobe.py`: the things it wears as layers, their check and their GIFs (`show`)
- `chat.py`: thinking about a question, having an answer or none, and talking
- `themes.py`: the palettes of the themes, and the colours of the app around them
- `export_sprites.py`: writes the images of every theme, the click shapes and the colours the app uses
- `icon.py`: the icon in all its sizes, from Peeko's face or from the whole drawing
- `render.sh`: renders everything into `gifs/`

## Character

Everything the app tells the user comes from Peeko: no bare panels, pop-ups or system wording. Data may sit under what Peeko says, never without it.

- Speaks in the first person, in one short sentence that fits on one or two bubble lines.
- Calm, curious and a little dry. Notices things, does not lecture, never blames the user.
- Stays honest: a joke never hides a problem, and a problem is named plainly (which part, how much).
- Face and words agree: when Peeko says it is hot, Peeko looks hot.
- Always alive: whatever Peeko feels shows from the hidden paw tips to standing outside, and one state flows into the next instead of jumping.

## Moods

A mood is how Peeko feels about something, such as heat. It is a full set of drawings, so that Peeko looks the same way wherever it is:

| Sheet | Shows | Frames |
| --- | --- | --- |
| `hint` | paw tips while hidden: frame 0 rests, the rest is one move of the paws | any number |
| `peek` | coming out halfway and looking | same as calm |
| `walk` | walking out and in | same as calm |
| `idle` | standing outside, loops | any number |
| `turn`, `arrive` | from facing us to walking off, and from walking in to facing us | any number |
| `enter`, `leave` | play once when the mood begins or ends while standing outside | any number |
| `peek_enter`, `peek_leave` | the same while peeking | any number |
| `hint_enter`, `hint_leave` | the same for the hidden paws | any number |

When a mood begins while Peeko hides, it can come out halfway by itself to show it, at most once every three minutes. It comes out as it was and changes where it can be seen. When the mood is over, it comes out once more to show that too. The rest of the time only the paws tell, more often than when calm.

To add one (low battery, a finished agent, rain...):

1. Draw its sheets and add them to `moods` in `export_sprites.py`, then run it. It writes the images and the click shapes.
2. Add it to `Mood` in `crates/core/src/pet.rs`: its name, how often the paws move, and whether it is worth coming out for.
3. Decide in `Mood::of` when Peeko feels it, and give it words in `speech.rs` and `crates/core/words/`.

The tests check that every mood has every sheet.

## Themes

A theme is one palette for Peeko and one for everything around it, by day and by night: rose, lavender, gold, mint, ocean and coal. Only rose is chosen by hand. The app's colours in the others are worked out from it: the same lightness, another hue. So everything stays as easy to read, and `themes.py` stops when something is not.

What Peeko plays with keeps its own colours (fish, coin, umbrella, water), and so do rain, snow and the warning about the heat, which is red instead of orange only in gold. In the heat Peeko reddens in every theme. Green, blue and purple would turn grey on the way there, so they pass through a `blush`. The icon of the app stays rose, the faces in the tray and the window do not.

When the theme changes, the new colours appear above the old ones, with Peeko in the middle of whatever it does.

To add one: put it into `PETS` and `SHADES` in `themes.py`, run `export_sprites.py` and `icon.py`, and add it to `Colour` in `crates/core/src/settings.rs` in the same order, with its name in every language.

## Things to wear

Peeko can wear one thing on the head, one on the face and one around the neck. `wear.py` draws them wherever Peeko is drawn (from the front, from the side, around the edge, turning), so every act has them without knowing. `wardrobe.py` takes the difference to the bare picture as a layer: one for each thing, for all themes and together with everything in the other places. The app shows them above its own sheets (`Worn.qml`), and a click on a hat is one on Peeko (`hats.rs`).

- What has to be bought is also in `SHOP` (`crates/core/src/shells.rs`) with its price. The window shows it in the showcase, where Peeko tries it on, and among the other things once it was bought. In `Sections.qml` it stands in the order of the choices in `settings.rs`.
- An act that needs the place itself is in `OFF`: what is there hops off, dissolves, and comes back the same way.
- What sits on one side stays on that side of Peeko. Walking to the left is a mirrored picture, so it has a layer of its own (`walk_left`).
- Nothing covers the eyes or the mouth, and nothing red goes around the neck: there it looks like blood.
- It has to stand out in every theme and on light and dark ground.

To add one: draw it in `wear.py` and add it to `ITEMS`, run `wardrobe.py`, which stops when a layer does not fit, then `wardrobe.py show`, and look at every picture in which it turns. Then run `wardrobe.py export`, and add it to `Wear` and its choices in `crates/core/src/settings.rs`, to the list in `Sections.qml` in the same order, and its name to every language. The layers are made from the sheets, so export them anew after changing any drawing of Peeko.

## Transitions

Nothing changes at once. Peeko starts something new only from a pose that fits it, so everything that plays once starts and ends close to the first frame of the loop around it (`idle`, `sleep`, the looking part of `peek`). When something else is waiting, Peeko first finishes what it is doing or takes it back, whichever is shorter, at eight times the speed or more. That takes about half a second at most. A test plays thousands of random transitions and fails when one is cut.

## Sleep

After four minutes without a click or news Peeko starts to yawn, and after five (or as set) it dozes off. It lies on its belly: chin on the paws, tail along the floor, the gills loose but apart from each other. `sleep` loops, with a `dream` in between now and then. A click, news about the computer or a change of mood wakes it. It never falls asleep while there is news.

While it sleeps and the pointer has not moved over it or the panel for half a minute, the panel rests too: the fans run down, the readings come every 5 seconds, and only every other frame of `sleep` is shown. The user may leave the panel open all night, and this takes a third of the CPU. The pointer brings the panel back without waking Peeko.

## Weather

Peeko knows the weather only after the user has chosen a city. Rain, snow, cold and strong sun each have an act, which comes up now and then while that weather lasts. What falls past Peeko takes no clicks (`shapes` in `export_sprites.py`).

When rain or snow is likely within two hours, Peeko looks out from the edge once with a small cloud above it (`peek_rain`, `peek_snow`), at most every three hours and only if the setting allows it. When it comes out after that, it says what is coming and shows the act first. News about the computer still comes before the weather.

## Agents

A small robot fish stands for an AI agent, and a food bowl for its limit. The fish swims around Peeko while an agent works (`work`), knocks at the glass when one waits for an answer (`ask`), and lands on Peeko's head when one has finished (`done`). It pushes the bowl in from the right and out again from the left, always with its head. Peeko eats until one pellet is left when a limit is nearly used up (`hungry`), and fills the bowl when a limit starts anew (`fed`). The fish and the bowl take no clicks.

Peeko comes out once for every piece of news: an agent that waits, a limit that runs low or starts anew, a job that is done after 30 seconds or more (a setting). An agent also waits when its last reply ends with a question mark. The fish shows at the edge what it is about (`peek_ask`, `peek_hungry`, `peek_fed`, `peek_done`), and Peeko looks at it. There too it pushes the bowl with its head, in from the right and out from the left. When Peeko comes out after that, it acts the news out first and says it. Trouble with the computer still comes before that, the weather after it.

Each kind of agent gets its own robot sea animal. Mascots of other companies, such as Clawd, belong to them, so please draw no look-alikes either.

## Exchange rates

A coin stands for the exchange rates the user has chosen. On a calm day Peeko tosses it (`toss`). When one of them moved at least 2% since the day before, a wave from the edge carries the coin up (`rise`) or the coin sinks through the water (`sink`). Peeko watches both with the same curiosity: a rise is good news for one user and bad news for another. The coin has no currency sign, and it and the water take no clicks.

After such a change Peeko also comes out, once for the rates of one day, with the coin on a little wave above it (`peek_rise`, `peek_sink`), and then says what changed. It only says what happened, never what to do about it. Rates come last: trouble with the computer, agents and the weather speak first.

## Music

While something plays, Peeko puts on headphones, nods, sways, hops and takes them off again (`music`): first when it comes out or the music starts, then about every other time it does something by itself. Not in the heat, and not asleep. Its beat is always the same, since the real one would mean listening to the sound. The notes take no clicks. The left paw lies in front of the tail, which has the same colour, so only the right one keeps the beat.

## Breaks

After a while at the computer Peeko looks around the edge and suggests a break in a few words. Called out within five minutes of that, it stretches with the user once (`stretch`), after the news and before the music. It asks at most twice, 15 minutes apart, never counts out loud how long somebody has worked and claims nothing about health. Whoever comes back from a break it asked for is welcomed the next time it is out.

## In the hand

The user can take Peeko by the head and drag it along the edge, without a switch for it: a few pixels tell that from a click. It is lifted off the ground (`pick_up`), hangs there (`held`) and is put down (`put_down`), also in the heat. Around the edge it keeps the pose it has. The panel, the bubbles and the cards fade out meanwhile and come back where it lives now.

`held` has all speeds in one sheet: first being held still, then from being pulled up to being let down (`carry.rs` picks the frame). The head stays with the hand, everything else streams the other way. Every speed needs the same number of frames, and neighbours may differ only a little, since they follow each other.

## Chat

While a question from the chat is open, Peeko thinks: a cloud grows (`ponder`) and stays with three hopping dots (`think`, loops). With an answer the cloud bursts (`found`) and Peeko talks, one sentence for every 80 characters and three at most, by turns with a paw (`talk_paw`) and without (`talk`). Without an answer the cloud turns grey and shrinks (`give_up`). Every mood has all of them. After the last sentence it may do an act, because the user has asked for it or because it fits what was said. The answer stays in the bubble meanwhile.

The cloud never comes or goes at once. When nobody waits for the thought any more, or something else is more urgent, it shrinks the way it grew. A click does not disturb the thinking, but it cuts the talking short. The cloud takes no clicks.

## Bubble and panel

The bubble has only what Peeko says, with its tail at the mouth. Everything to read or to press is in the panel below, and Peeko stands on it: the shadow (row 41 of a pose) lies on its upper edge, so nothing is drawn below that row.

Its pages are pictures at the top left: a screen, the robot fish, the coin, a cloud and an alarm clock. The name of the open one stands at the right, beside the buttons, and gives way to the name of another while the pointer is on that.

The panel opens as small as it can. Only the weather page is taller: now, the next 24 hours in steps of three, today in detail, and seven days. The panel grows once that page is chosen, and where the screen ends too soon Peeko moves up with it. The next time it opens with the first page again. The link to the source stands at the very bottom of the page and nowhere else in the panel.

The tools have a page too: the time and the date, and a row each for a focus, a countdown, an alarm and a stopwatch. A click on a number lets it be typed: `90` or `1:30`, and `745` for 07:45. Enter and a click elsewhere take it, Escape does not. A row only sets and starts; what runs hangs on its card below, with everything that can be done to it. Values change with the arrows or the wheel, faster while an arrow is held, and what was started last is there again the next time. The clock shows no seconds, because the panel may stay open all night. A focus sends Peeko to the edge at once; the others leave the panel open, so that their card can be seen coming. With four cards the buttons turn pale and a line below says why.

The word behind the alarm says when it rings, and a click changes it: today or tomorrow, every day, weekdays, weekends. While it is one that comes again, the seven days stand below as keys and each can be picked on its own. Those that come again stand at the end of the page, three at most, each with a switch for the holidays. They have no card until they ring, or one would always hang there and the panel would never be empty below. The answer to a ringing one leaves it for its next day. A chat can set them too, also for single days and with a name, which stands behind the days as far as there is room. However many were missed while the computer was off, Peeko tells one.

Small buttons in the panel, on the cards and at the edge (`Pill.qml`) are keys made of pixels: stepped corners, and a side in the colour of the theme below the face. A pressed one goes down onto its side.

In a chat the user has a bubble of their own above Peeko's, in a dark colour nobody takes for Peeko's, with a smaller tail on the left. What can be pressed there (two questions to begin with, trying again) stands above that bubble as small buttons without a rim, in one row, and goes once something is written: inside the bubble it looked like a part of the text. Both grow upwards. Once they no longer fit below the top of the screen their lines get longer, to the left, and only as much as needed.

## Cards and the time at the edge

Countdowns, alarms and stopwatches are cards that hang on two cords below the panel, one below the other. They come only once the panel is there: they fall out from behind it, swing a little and come to rest, and what moves does so in whole pixels. Where the screen ends too soon they hang to the left of the panel, two in a column. When the panel grows over their place, they slide there behind it. A card that rings swings until somebody answers. One that was deleted stays for a few seconds, so that it can be brought back. Its time stands still meanwhile, but goes on as if nothing had happened once it is back.

A click on the CPU or the RAM in the panel hangs up a card with who uses the most of it, six at most. Behind each name lies a bar, as long as its share of the first one. An app has its own icon, a service a small cog, and the card a small chart. While it hangs, rows slide to their new places and the card grows or shrinks with them. The same click again pulls it up, a click on the other row fades its contents over in place.

What plays has a card too, below the timers: the cover, the title, who it is by, how far it is, the buttons and the volume. What a player cannot do is not there: a radio station has no bar and a lower card. A live stream says that it is live in place of the bar and only winds back. YouTube gives one an end that moves on, so Peeko needs to see it move first. Without a cover there is a note in its place. The volume turns pale while it cannot be changed, which is so for most players after a pause. The card is there while something plays and for ten minutes after a pause. The words of a new track fade in where the old ones were. Peeko never comes out for it.

While Peeko hides, all countdowns and stopwatches stand below its paws at the edge, one below the other and without cords. An alarm is there only while it rings. They go in before Peeko comes out all the way, never together with it.

When something rings, Peeko only looks around the edge, with the news and the buttons for it in the small bubble. It stays until somebody answers, and never opens the panel by itself. If it is outside already, it waves up to three times instead.

The sound is three soft wooden notes going up, every four seconds for a minute at most.

## Tips

When the setting allows it, Peeko looks around the edge every few hours with a tip in a small bubble. It comes out as always, and only its mouth moves while the bubble is there (`peek_talk`). News takes its place at once.

## Acts

An act is a little thing Peeko does once while it stands outside: a reaction to a click, or something that comes to its mind when nothing happens. Acts belong to a mood. A change of mood and the close button always come first, and what Peeko says about an act never hides news about the computer.

To add one:

1. Draw it and add it to its mood in `moods` in `export_sprites.py`, under a name that is not one of the sheets above, then run it.
2. Add it to `Act` in `crates/core/src/acts.rs`, and give it a few words of at most 24 characters in `crates/core/words/`, or none.
3. Add it to `reactions`, `fidgets` or `GAMES`. In the first two, listed more than once means more often. Games are the longer ones, about one a minute. Each says how often it comes and when: by day, at night or only in winter (which is June to August for a city in the south). And none comes again before two thirds of the others were shown.
4. A longer act can say something new on the way: give `later` the frame and the words.
5. If it makes sense to ask for it in a chat, add it to `SHOWS` in `acts.rs` and to `crates/core/persona/acts.md`. Not if it stands for news or brings shells.

What an act can be told with comes from `stage.py`: a `Story` takes poses and what is drawn with them, part by part, and a list or a function of the frame moves anything in them. New ones go into `hobbies.py`. Most need no words.

The plant is one game with five acts (`sprout`, `leaves`, `tall`, `bud`, `bloom`). Peeko waters it once a day at most, and each time the next act comes, also after a restart. One that was broken off comes again. After the flower it sows anew.

The sea brings Peeko shells (`shell`), the first time it is out on a day. It comes after warnings, news and a break, never in the heat, and Peeko does not come out for it. Like the plant it counts only once it was seen to the end. Shells buy things to wear (`SHOP` in `crates/core/src/shells.rs`): they are earned by days with Peeko, never with money, clicks or a series of days, and nothing takes them away.

## At the edge

While Peeko hides it does something small in place of a tap of its paws now and then (`corners.py`, `Corner` in `crates/core/src/corners.rs`): about every seven minutes, less often or more with its energy. It is silent, says nothing, takes no clicks and is over within half a second when somebody comes to the edge. Never in the heat, while a time stands at the edge, or while the desktop is set to Do Not Disturb. The user can turn it off.

To add one: draw it in `corners.py`, starting and ending with the paws at rest, with everything coming from behind the edge, since the left side of the picture is in the middle of the screen. Then run the export and add it to `Corner`.

While the user focuses it reads there instead (`focus.py`, the `Read…` sheets in `pet.rs`), above the time that is left. That may last for an hour and a half, so it hardly moves: every 12 to 22 seconds it reads two lines, where nothing but the eye moves, every third time it turns the page, and once in a few minutes something is funny. In between it stands quite still and costs nothing. It takes the book away when somebody comes, in the heat, and when the focus is over or paused. The page that turns stays below the eye, and the fish on the cover is small, or the paw would hide its tail.

## Design rules

- Three gills per side in every pose, unless hidden behind the screen edge. They show the mood: up when happy, hanging when sad or asleep.
- Arms are short, in one piece, start at the shoulder and have no elbow. They move with the body.
- Paws are blunt and rounded. Use fingers only when a raised hand is the point (waving, celebrating, needing approval), and never move a single finger alone.
- Thinking uses no hand. Neither does cooling off: sweat is shaken off like water, not wiped.
- Poses must not look human: no waist, no long torso, no spread arms at the edge.
- At the screen edge, draw only what fits inside the screen. The body always runs past the edge, and only the tail shows above the head.
- Keep the mouth level on a tilted head: at 5 px wide, a tilt breaks its shape.
- While hidden, only two paw tips stay on the edge. Apart from the little things in "At the edge" they rest almost all the time and tap once every few minutes, or about twice a minute in a strong mood. The peek starts from these same pixels.
- Themes change the palette only: every shape stays the same, and the export fails if one does not.

## Known weak spots

- Sleeping and error look alike from a distance.
- Paws stand out less on dark morphs.
- Tilted sprites have slightly jagged edges.
