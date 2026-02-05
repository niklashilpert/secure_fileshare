# secure_fileshare
This is my personal implementation of a secure file share application using AES256.

Possibilities:
- Store files on server by name (forever)
- Implement filesystem on server (with folder structure and CRUD abilities)
- Sender adds self to list and waits for receiver to acknowledge the transfer (synchronous).
- Sender sends file to server and receiver can then download it asynchronously (deleting the file after).

Decision:
- Store files by name on the server.
- Senders encrypt the file and send it to the server.
- The server stores the files in their encrypted state, cannot be read by the admin.
- Receivers can request the file and decrypt with the password.
- The files have an expiry date.

FileHeader:
- FileName (encrypted with same password)
- Expiry date
- Length