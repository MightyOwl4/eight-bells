#!/bin/sh
# Makes the app's bells from three recordings on Freesound, all CC0:
#   a ship's bell by Sojan
#     https://freesound.org/people/Sojan/sounds/353233/  (single ring)
#     https://freesound.org/people/Sojan/sounds/353232/  (two chimes)
#   a tubular bell by ani_music
#     https://freesound.org/people/ani_music/sounds/165331/
# Put the three files in tools/bell-sources/ (not kept in the repo) and
# run this in any image that has ffmpeg, from the repo's root:
#   sh tools/make_bells.sh
#
# Ship's bells are struck in pairs. One stroke ahead of a cap, a pair
# when it is reached — and eight bells, the end of the watch, for
# bedtime, on a deeper bell. A commitment is another bell altogether:
# one heavy toll, not to be taken for the rest.
set -e
SRC=tools/bell-sources
OUT=app/src-tauri/sounds
ONE=$(ls $SRC/*single-ring* | head -1)
TWO=$(ls $SRC/*two-chimes* | head -1)
TOLL=$(ls $SRC/*ubular* | head -1)
END="volume=6dB,alimiter=limit=0.95"
ENC="-ac 1 -ar 44100 -c:a libvorbis -q:a 5 -map_metadata -1 -y -v error"
DEEP="asetrate=44100*0.8,aresample=44100"
ONE_CUT="atrim=start=0.13:end=3.4,asetpts=PTS-STARTPTS"
TWO_CUT="atrim=start=0.37:end=2.9,asetpts=PTS-STARTPTS"

ffmpeg -i "$ONE" -af "$ONE_CUT,afade=t=out:st=2.6:d=0.65,$END" $ENC $OUT/cap_ahead.ogg
ffmpeg -i "$TWO" -af "$TWO_CUT,afade=t=out:st=1.9:d=0.6,$END" $ENC $OUT/cap_reached.ogg
# already as loud as it should be: only the end is eased
ffmpeg -i "$TOLL" -af "afade=t=out:st=4.0:d=0.5" $ENC $OUT/commitment.ogg
ffmpeg -i "$ONE" -af "$ONE_CUT,$DEEP,afade=t=out:st=3.3:d=0.8,$END" $ENC $OUT/bedtime_ahead.ogg
ffmpeg -i "$TWO" -filter_complex "[0]$TWO_CUT,$DEEP,asplit=4[a][b][c][d];[b]adelay=1800[b];[c]adelay=3600[c];[d]adelay=5400[d];[a][b][c][d]amix=inputs=4:normalize=0,afade=t=out:st=7.7:d=0.8,$END" $ENC $OUT/bedtime.ogg
