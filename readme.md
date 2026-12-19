Right now it's just a simple email forwarder that works by SMTP.
Expects following in .env
SMTP_USERNAME= SMTP server credentials
SMTP_PASSWORD= SMTP server credentials (I used gmail app password to test for example)
SMTP_SERVER= SMTP server address
EMAIL_DESTINATION_NAME= Display name of destination email
EMAIL_DESTINATION_ADDRESS= Destination email address (where the email sends to)


It runs at port 5000, Endpoint is /sendMail with method POST
Expects JSON containing "email" for the sender email, and "body" for what's in the contact form.

