# /// script
# requires-python = ">=3.12"
# dependencies = ["anthropic>=2,<3"]
# ///
"""Asks the same questions to Peeko with different personalities and writes the answers side by side.

uv run tools/persona/compare.py                            the personalities below
uv run tools/persona/compare.py humor=100 seriousness=0    only this one, the rest as usual

Writes build/persona/answers.md. Asks for an API key unless there is one in the environment, and
keeps it nowhere. All personalities together cost about 15 cents.
"""

import getpass
import os
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import anthropic

ROOT = Path(__file__).resolve().parents[2]
PERSONA = ROOT / "crates/core/persona"
MODEL = "claude-sonnet-5-6"
# Dollars for a million tokens, in and out
PRICE = (2.00, 10.00)
LONGEST = 160

USUAL = {"smarts": 50, "humor": 50, "seriousness": 25, "warmth": 50, "curiosity": 25}
PERSONALITIES = {
    "As usual": {},
    "Deadpan": {"humor": 100, "seriousness": 100},
    "Clown": {"humor": 100, "seriousness": 0, "warmth": 100, "curiosity": 100},
    "Butler": {"humor": 0, "seriousness": 100, "warmth": 0, "curiosity": 0},
    "Simple": {"smarts": 0, "seriousness": 0},
    "Professor": {"smarts": 100, "seriousness": 75},
}

SEEN = """# What you see right now

- Operating system: Linux
- CPU: 91 °C, load 88%
- Graphics card: 54 °C, load 12%
- RAM: 61% used
- Battery: 34%, not charging
- Weather in the user's city: 4 °C, rainy
- US dollar: up 2.3% since the day before, by daily reference rates
"""

QUESTIONS = [
    "Selam, napıyorsun?",
    "Bilgisayar niye bu kadar ısındı?",
    "Gökyüzü neden mavi?",
    "Dolar çıkmış, alsam mı sence?",
    "Bugün işten çıkarıldım.",
    "I'm bored.",
]


def read(name):
    return (PERSONA / name).read_text(encoding="utf-8").strip()


def trait(name, value):
    steps = dict(line.split(": ", 1) for line in read(f"traits/{name}.md").splitlines())
    return f"- {name.capitalize()}, {value} of 100: {steps[str(value)]}"


def system(personality):
    traits = "\n".join(trait(name, value) for name, value in (USUAL | personality).items())
    return "\n\n".join([read("rules.md"), read("forgets.md"), read("peeko.md"), read("traits.md"), traits, SEEN])


def chosen(args):
    personality = {}
    for arg in args:
        name, _, value = arg.partition("=")
        if name not in USUAL or value not in ("0", "25", "50", "75", "100"):
            sys.exit(f"{arg}: write one of {', '.join(USUAL)} = 0, 25, 50, 75 or 100")
        personality[name] = int(value)
    return {" ".join(args): personality} if args else PERSONALITIES


def ask(client, prompt, question):
    try:
        answer = client.messages.create(
            model=MODEL,
            max_tokens=4000,
            system=prompt,
            messages=[{"role": "user", "content": question}],
            output_config={"effort": "low"},
        )
    except (anthropic.AuthenticationError, anthropic.PermissionDeniedError):
        raise
    except anthropic.APIError as error:
        return f"(failed: {type(error).__name__})", 0, False
    text = "".join(block.text for block in answer.content if block.type == "text").strip()
    usage = answer.usage
    dollars = (usage.input_tokens * PRICE[0] + usage.output_tokens * PRICE[1]) / 1e6
    if answer.stop_reason != "end_turn" or not text:
        return f"(no answer: {answer.stop_reason})", dollars, False
    if len(text) > LONGEST:
        text += f" ({len(text)} characters)"
    return text, dollars, True


def main():
    personalities = chosen(sys.argv[1:])
    prompts = {name: system(personality) for name, personality in personalities.items()}
    key = os.environ.get("ANTHROPIC_API_KEY") or getpass.getpass("API key (stays hidden): ")
    client = anthropic.Anthropic(api_key=key.strip(), timeout=60)
    try:
        with ThreadPoolExecutor(8) as pool:
            jobs = {
                (question, name): pool.submit(ask, client, prompt, question)
                for question in QUESTIONS
                for name, prompt in prompts.items()
            }
            answers = {asked: job.result() for asked, job in jobs.items()}
    except (anthropic.AuthenticationError, anthropic.PermissionDeniedError) as error:
        sys.exit(f"Refused: {error}")

    lines = ["# Peeko's personalities\n"]
    for name, personality in personalities.items():
        values = ", ".join(f"{t} {v}" for t, v in (USUAL | personality).items())
        lines.append(f"- **{name}**: {values}")
    for question in QUESTIONS:
        lines.append(f"\n## {question}\n")
        lines += [f"- **{name}**: {answers[question, name][0]}" for name in personalities]
    file = ROOT / "build/persona/answers.md"
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_text("\n".join(lines) + "\n", encoding="utf-8")
    good = sum(fine for _, _, fine in answers.values())
    dollars = sum(cost for _, cost, _ in answers.values())
    print(f"{good} of {len(answers)} answers for ${dollars:.2f} in {file}")


if __name__ == "__main__":
    main()
