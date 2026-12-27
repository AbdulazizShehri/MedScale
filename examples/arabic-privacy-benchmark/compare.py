"""Reproducible synthetic challenge. No patient data, network or time-based seed."""
import argparse
import json
import re
import subprocess
from collections import Counter

DIGITS = ["0123456789", "٠١٢٣٤٥٦٧٨٩", "۰۱۲۳۴۵۶۷۸۹"]
STYLES = [
    ("msa", "الاسم:", "حضرت اليوم للفحص"),
    ("gulf", "المريضة:", "جت اليوم عشان الفحص"),
    ("egyptian", "اسم المريضة:", "جت النهارده للكشف"),
    ("levant", "Patient:", "إجت اليوم عالفحص"),
    ("maghreb", "Name:", "جات اليوم للفحص"),
]


def cases():
    for i in range(10000):
        style, label, context = STYLES[i % 5]
        digits = DIGITS[(i // 5) % 3]

        def num(x):
            return str(x).translate(str.maketrans(DIGITS[0], digits))

        first = ["نورة", "مريم", "هدى", "سارة"][(i // 15) % 4]
        family = ["السالم", "التجريبية", "بن سالم", "القحطاني"][(i // 60) % 4]
        name = f"{first} سالم {family}"
        phone = num("0550000000" if i % 2 else "+966 55 000 0000")
        date = num(f"1447/06/{1+i%28:02}هـ" if i % 4 < 2 else f"2025-03-{1+i%28:02}")
        national = num("1098765439")
        clinical = [num(60 + i % 39), num(f"{115+i%20}/{75+i%11}"), "500 mg", num("7.2")+"%"]
        prompt = label if i % 10 else "راجعت العيادة"
        text = (f"{prompt} {name}، {context}، هاتف: {phone}، تاريخ: {date}، ID: {national}، "
                f"النبض {clinical[0]}، الضغط {clinical[1]}، metformin {clinical[2]}، HbA1c {clinical[3]}")
        yield style, text, [name, phone, date, national], clinical


def mask(text, spans):
    chars = list(text)
    for start, end in spans:
        chars[start:end] = "*" * (end-start)
    return "".join(chars)


def evaluate(run):
    total, groups = Counter(), {}
    unique = set()
    for style, text, identifiers, values in cases():
        unique.add(text)
        result = run(text)
        leaked = [any(token in result.split('،', 1)[0] for token in name.split()) if j == 0 else
                  any(ch.isdigit() for ch in result.split(["", "هاتف: ", "تاريخ: ", "ID: "][j], 1)[-1].split("،", 1)[0])
                  for j, name in enumerate(identifiers)]
        lost = [v not in result.split(label, 1)[-1].split("،", 1)[0] or label not in result
                for label, v in zip(["النبض ", "الضغط ", "metformin ", "HbA1c "], values)]
        for counter in [total, groups.setdefault(style, Counter())]:
            counter.update(dict(cases=1, notes_with_leaks=int(any(leaked)), lost_values=sum(lost),
                                notes_with_loss=int(any(lost)), name=int(leaked[0]), phone=int(leaked[1]),
                                date=int(leaked[2]), national_id=int(leaked[3])))
    print(json.dumps(dict(unique=len(unique), total=total, groups=groups), indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("engine", choices=["regex", "presidio", "spacy", "cli", "batch"])
    parser.add_argument("--exe", default="medscale")
    args = parser.parse_args()
    if args.engine == "batch":
        payload = "".join(json.dumps({"text": row[1]}, ensure_ascii=False) + "\n" for row in cases())
        raw = subprocess.check_output([args.exe, "batch", "--max-lines", "10000", "--input", "-", "--policy", "saudi_pdpl"],
                                      input=payload.encode("utf8"))
        rows = [json.loads(line) for line in raw.splitlines()]
        if len(rows) != 10000 or not all(r["receipt_verified"] and r["policy_name"] == "saudi_pdpl" for r in rows):
            raise ValueError("Incomplete batch or unverified receipt")
        outputs = iter(rows)
        evaluate(lambda _: next(outputs)["redacted_text"])
    elif args.engine == "regex":
        evaluate(lambda t: re.sub(r"\d+", "[NUM]", t))
    elif args.engine == "spacy":
        import spacy
        nlp = spacy.load("en_core_web_sm")
        tagged = iter(nlp.pipe((row[1] for row in cases()), batch_size=64))
        evaluate(lambda t: mask(t, [(e.start_char, e.end_char) for e in next(tagged).ents
                                    if e.label_ in {"PERSON", "DATE", "CARDINAL", "GPE", "ORG"}]))
    elif args.engine == "presidio":
        from presidio_analyzer import AnalyzerEngine
        from presidio_analyzer.nlp_engine import NlpEngineProvider
        nlp = NlpEngineProvider(nlp_configuration={"nlp_engine_name": "spacy",
            "models": [{"lang_code": "en", "model_name": "en_core_web_sm"}]}).create_engine()
        analyzer = AnalyzerEngine(nlp_engine=nlp)
        evaluate(lambda t: mask(t, [(s.start, s.end) for s in analyzer.analyze(text=t, language="en")]))
    else:
        def cli(t):
            reply = subprocess.check_output([args.exe, "privacy", "deidentify-text", "--text", t,
                                             "--policy", "saudi_pdpl", "--json"])
            return json.loads(reply)["redacted_text"]
        evaluate(cli)
