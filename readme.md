# Disclaimer  
This whole project is an exercise while I learn and experiment with Rust. It's meant to handle JSON sent ot the endpoint and send an email through a defined SMTP server.
**It's by no means complete, production ready, or even best-practice following code at this stage. Treat it simply as learning and messing around!**  
That being said, comments, tips, and guidance are always welcome c:

# Readme  
Right now it's just a simple email forwarder that works through  SMTP.  
Expects following in .env  
SMTP_USERNAME= SMTP server credentials  
SMTP_PASSWORD= SMTP server credentials
SMTP_SERVER= SMTP server address  
EMAIL_DESTINATION_NAME= Display name of destination email  
EMAIL_DESTINATION_ADDRESS= Destination email address (where the email sends to)  
  
  
It runs at port 5000, Endpoint is /sendMail with method POST  
Expects JSON containing "email" for the sender email, and "body" for what's in the contact form.  

