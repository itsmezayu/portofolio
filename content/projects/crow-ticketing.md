+++
title = "Crow Ticketing"
weight = 2
description = "An internal ticketing app for group screenings. Staff scan a digital pass and confirm both attendance and package collection in one step."
[extra]
featured = true
category = "Event ticketing"
status = "Deployed for internal use"
stack = ["TypeScript", "React", "Vite", "Supabase"]
screens = [
 {file="pass", title="Digital Event Pass", alt="Sample mobile pass with screening time, auditorium, seat D09, and demo QR code", caption="Guests present their pass on a phone. This sample QR code cannot be used to enter an event."},
 {file="checkin", title="Check-in demo", alt="Tablet view with seat D09, package contents, and the Check-in & Claim Package action", caption="After one scan, staff verify the seat and package contents. A single confirmation records both attendance and collection."}
]
+++
Before a screening, organizers import a CSV or XLSX guest list. The preview flags duplicates and seat conflicts so the team can resolve them before issuing a Digital Event Pass to each guest.

## When the connection drops

Organizers can prepare one tablet with a local copy of the event data. If connectivity drops, the tablet queues claims locally. When the connection returns, the app syncs the queue and flags conflicts for review.
