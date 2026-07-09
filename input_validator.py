import re

EMAIL_PATTERN = re.compile(r"^([a-zA-Z0-9_\.\-]+)+@[a-zA-Z0-9\-]+\.[a-zA-Z]{2,}$")


def validate_email(value):
    return bool(EMAIL_PATTERN.match(value))


def process_signup(request):
    email = request.form.get("email", "")
    if not validate_email(email):
        return {"error": "invalid email"}, 400
    return create_account(email)
