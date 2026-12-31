# SPDX-License-Identifier: MIT OR Apache-2.0
"""Compose musical segments around a Vidni continuous review, outside the take list.

Bookends never masquerade as a recording or a new cue verification. The middle
uses the untouched diagnostic picture and sound, or, once a person has confirmed
and ratified that review, Vidni's final build of the same cut. The recorded version
must be timed again from its own review and remain separate from the draft.
"""
from pathlib import Path
import json
import hashlib
import subprocess

def read(path):
    return json.loads(Path(path).read_text())

def probe(path):
    return read_bytes(subprocess.check_output(["ffprobe","-v","error","-of","json","-show_streams",str(path)]))

def read_bytes(data):
    return json.loads(data)["streams"]

def stamp(s,sep="."):
    h,r=divmod(round(s*1000),3600000)
    m,r=divmod(r,60000)
    return f"{h:02}:{m:02}:{r//1000:02}{sep}{r%1000:03}"

def sec(s):
    h,m,z=s.replace(",",".").split(":")
    return 3600*int(h)+60*int(m)+float(z)

def parse(path):
    for block in path.read_text().strip().split("\n\n")[1:]:
        times,*words=block.splitlines()
        a,b=map(sec,times.split(" --> "))
        yield a,b," ".join(words)

def write_captions(path,caps):
    for ext,sep in (("vtt","."),("srt",",")):
        rows=["WEBVTT"] if ext=="vtt" else []
        for i,(a,b,words) in enumerate(caps,1):
            prefix=f"{i}\n" if ext=="srt" else ""
            rows.append(f"{prefix}{stamp(a,sep)} --> {stamp(b,sep)}\n{words}")
        path.with_suffix(".en."+ext).write_text("\n\n".join(rows)+"\n")

def combine(project,cut,opening,ending,score,film,audio,output,voice="draft",backdrop=None,blank=None,ground="black",drop=0,settle=None,treat="",finished=None,last="One imagined evening"):
    """Join the three parts. A `backdrop` is a film as long as the middle that
    shows wherever the review's near-black cards leave it room: each pixel is
    the lighter of the two, so the measured words and highlights stay exact.
    `blank` lists parts of the review to paint out under the backdrop, each as
    left, top, width, height and the first and last frame, or None for always, in the
    colour `ground`. `drop` moves the words down by that many pixels, leaving
    the top line of a tall review where it is. `settle` lists places where a new
    card fades in, as left, top, width, height and first frame; each shows the
    finished card from that frame, and holds the card before until it, so words change with a clean cut.
    `treat` is any filters for the sound of the middle, in its own time.
    `finished` is Vidni's final build of the middle, to use in place of the review it was
    confirmed from. It has to be timed exactly as that review. `last` names the ending
    in the chapters of a long cut."""
    full=project/"build/cues/full"
    base=f"{cut}-{voice}.review"
    body=full/(base+".mp4")
    data=read(full/(base+".json"))
    if hashlib.sha256(body.read_bytes()).hexdigest()!=data["sha256"]:
        raise ValueError("This review has been replaced. Rebuild the review and captions.")
    fps=data["fps"]
    short_of=0
    if finished:
        made=finished.parent
        for ending_of in [".en.vtt",".en.srt"]+([".chapters.txt"] if cut=="long" else []):
            if (made/(cut+ending_of)).read_text()!=(full/(base+ending_of)).read_text():
                raise ValueError(f"The final build has another {cut}{ending_of} than the review that was confirmed.")
        body=finished
        [length]=[int(v["nb_frames"]) for v in probe(body) if v["codec_type"]=="video"]
        # The sound may end inside the last frame, which the final build then leaves out.
        short_of=data["frames"]-length
        if short_of not in (0,1):
            raise ValueError(f"The final build has {length} frames, and the review that was confirmed {data['frames']}.")
    start,end=score[opening],score[ending]
    clips=[film/(opening+".mp4"),body,film/(ending+".mp4")]
    streams=[next(v for v in probe(p) if v["codec_type"]=="video") for p in clips]
    if len({(v["width"],v["height"],v["avg_frame_rate"]) for v in streams})!=1:
        raise ValueError("Match all three picture sizes and frame rates")
    counts=[int(streams[0]["nb_frames"]),data["frames"],int(streams[2]["nb_frames"])]
    for i,part in [(0,start),(2,end)]:
        if abs(counts[i]-part["duration"]*fps)>1:
            raise ValueError("Check the music edit against the film")
    if backdrop:
        back=next(v for v in probe(backdrop) if v["codec_type"]=="video")
        if [back["width"],back["height"],int(back["nb_frames"])]!=[streams[1]["width"],streams[1]["height"],counts[1]]:
            raise ValueError("The backdrop was made for another review. Render it again.")
    lengths=[n/fps for n in counts]
    lead,close=lengths[0],sum(lengths[:2])
    out=output.with_suffix(".mp4")
    temp=output.with_suffix(".new.mp4")
    args=["ffmpeg","-hide_banner","-v","error","-y"]
    for f in clips+[audio/(opening+".wav"),audio/(ending+".wav")]:
        args+=["-i",str(f)]
    if backdrop:
        args+=["-i",str(backdrop)]
    filters=[]
    for i,j in enumerate([3,1,4]):
        # Fill a possible single frame left over by a non-integral audio duration.
        source=f"[{i}:v]"
        if backdrop and i==1:
            # Before the RGB conversion: drawbox reads planar RGB as YUV.
            wipe="".join(f"drawbox=x={x}:y={y}:w={w}:h={h}:color={ground}:t=fill"+(f":enable='between(n,{a},{b})'" if b is not None else "")+"," for x,y,w,h,a,b in blank or [])
            words="[1:v]"
            if short_of:
                # Held before the film is laid under it, so the film still plays to its end.
                filters.append(f"[1:v]tpad=stop_mode=clone:stop={short_of}[whole]")
                words="[whole]"
            if settle:
                # Vidni crossfades for 0.35 seconds, so 11 frames on it is done.
                late,(x,y,w,h)=11,settle[0][:4]
                on="+".join(f"between(n,{s[4]},{s[4]+late-1})" for s in settle)
                # A section can start its fade up to three frames early.
                off="+".join(f"between(n,{s[4]-3},{s[4]-1})" for s in settle)
                filters.append(f"{words}split=3[now][next][past];[past]tpad=start=3:start_mode=clone,crop={w}:{h}:{x}:{y}[past];[next]trim=start_frame={late},setpts=PTS-STARTPTS,crop={w}:{h}:{x}:{y}[next];[now][next]overlay={x}:{y}:enable='{on}':eof_action=pass[ahead];[ahead][past]overlay={x}:{y}:enable='{off}':eof_action=pass[clean]")
                words="[clean]"
            if drop:
                filters.append(f"{words}{wipe}split[line][rest];[line]crop=iw:40:0:0[line];[rest]crop=iw:ih-{drop+40}:0:40,pad=iw:ih+{drop+40}:0:{drop+40}[rest];[rest][line]overlay=0:0,format=gbrp[words]")
            else:
                filters.append(f"{words}{wipe}format=gbrp[words]")
            filters.append(f"[5:v]format=gbrp[acted];[words][acted]blend=all_mode=lighten:shortest=1[laid]")
            source="[laid]"
        filters.append(f"{source}scale=out_range=tv,format=yuv420p,setsar=1,tpad=stop_mode=clone:stop=2,trim=end_frame={counts[i]},setpts=PTS-STARTPTS[v{i}]")
        level="loudnorm=I=-15.5:TP=-2:LRA=9," if i!=1 else treat+"," if treat else ""
        filters.append(f"[{j}:a]{level}aresample=48000,aformat=channel_layouts=stereo,apad,atrim=end_sample={round(lengths[i]*48000)},asetpts=N/SR/TB[a{i}]")
    filters.extend(["[v0][v1][v2]concat=n=3:v=1:a=0[v]","[a0][a1][a2]concat=n=3:v=0:a=1[a]"])
    # A final build holds chapter marks of its own, timed without the opening.
    subprocess.run(args+["-filter_complex",";".join(filters),"-map_chapters","-1","-map","[v]","-map","[a]","-t",str(sum(lengths)),"-c:v","libx264","-crf","15","-preset","veryfast","-threads","12","-c:a","aac","-aac_pns","0","-b:a","224k","-movflags","+faststart",str(temp)],check=True)
    temp.replace(out)
    caps=[(a+offset,b+offset,w.replace("|"," ")) for offset,rows in [
        (0,start["lyrics"]),(lead,parse(full/(base+".en.vtt"))),(close,end["lyrics"])] for a,b,w in rows]
    write_captions(output,caps)
    chapters=[]
    if cut=="long":
        for line in (full/(base+".chapters.txt")).read_text().splitlines():
            at,title=line.split(" ",1)
            m,s=map(int,at.split(":"))
            chapters.append([0 if not chapters else lead+m*60+s,title])
        chapters.append([close,last])
        output.with_suffix(".chapters.txt").write_text("".join(f"{int(t)//60}:{int(t)%60:02} {title}\n" for t,title in chapters))
    highlights=[]
    for c in data["emphasis"]:
        d=c["display"]
        if not d or not c["interval"]:
            raise ValueError(f"No timing for {c['key']}")
        highlights.append(dict(id=c["line_id"],text=c["phrase"],start=lead+d["start"]/fps,
                               end=lead+d["end"]/fps,boxes=c["boxes"],cutoff=d["cutoff"]))
    return dict(edition="final" if finished else "private review",file=out.name,duration=sum(lengths),start=lead,ending=close,
                captions=caps,highlights=highlights,chapters=chapters,size=data["size"],fps=fps)
