"""Writes Valve's text format."""


def block(name, content, depth=0):
    """`content` is pairs, whose values are text or more pairs."""
    tabs = "\t" * depth
    lines = [f'{tabs}"{name}"', tabs + "{"]
    for key, value in content:
        if isinstance(value, str):
            lines.append(f'{tabs}\t"{key}"\t\t"{checked(value)}"')
        else:
            lines += block(key, value, depth + 1)
    return [*lines, tabs + "}"]


def checked(text):
    if '"' in text or "\\" in text or "\n" in text:
        raise ValueError(f"{text!r} can't have quotes, backslashes or new lines")
    return text


def write(name, content):
    return "\n".join(block(name, content)) + "\n"
