# python3 tools/test_trials.py: runs the trial functions with made-up creatures and players, without the game
import re, pathlib
D=pathlib.Path(__file__).resolve().parent.parent/"blockseed/data/blockseed/function"
class W:
    def __init__(s): s.sc={}; s.there=1; s.foes=0; s.loaded=True; s.hard=2; s.log=[]
    def hit(s,k,r):
        a,_,b=r.partition(".."); v=s.sc.get(k)
        if v is None: return False
        return v==int(r) if ".." not in r else (a=="" or v>=int(a)) and (b=="" or v<=int(b))
    def fn(s,name):
        if name=="trial/wave": s.log.append(f"wave {s.sc['#wave']}"); s.foes+=3 if s.sc['#wave']<4 else 1; return
        if name in("isle/angry","trial/storm","trial/win","trial/clean"): return
        if name=="trial/won": s.log.append("WON")
        if name=="trial/calm": s.log.append("calm")
        for l in (D/f"{name}.mcfunction").read_text().splitlines():
            if s.line(l.strip())=="ret": return
    def line(s,l):
        store=None
        while l.startswith("execute "):
            l=l[8:]
            while True:
                if m:=re.match(r"(if|unless) score (#\w+) bs matches (\S+) ",l):
                    if s.hit(m[2],m[3])!=(m[1]=="if"): return
                    l=l[m.end():]
                elif m:=re.match(r"store result score (#\w+) bs ",l): store=m[1]; l=l[m.end():]
                elif m:=re.match(r"store result (storage|bossbar) .*? run ",l): return
                elif l.startswith("run "): l=l[4:]; break
                elif l.startswith("if entity @a"): s.sc[store]=s.there; return
                elif l.startswith("if entity @e[tag=blockseed.foe"): s.sc[store]=s.foes if s.loaded else 0; return
                elif l.startswith(("as @e","as @a","in ")): return
                else: raise SystemExit("unknown: "+l)
        ret=l.startswith("return "); 
        if ret: l=l[7:]; l=l[4:] if l.startswith("run ") else ""
        if m:=re.match(r"scoreboard players (add|remove|set) (#\w+) bs (-?\d+)",l): v=int(m[3]); s.sc[m[2]]={"add":s.sc.get(m[2],0)+v,"remove":s.sc.get(m[2],0)-v,"set":v}[m[1]]
        elif l=="difficulty": s.sc[store]=s.hard
        elif l.startswith("function blockseed:"): s.fn(l[19:].split()[0])
        return "ret" if ret else None
def start(): w=W(); w.sc.update({"#trial":1,"#wave":0,"#wait":6,"#gone":0}); return w
def run(w,n,each=lambda w,t:None):
    for t in range(n):
        each(w,t)
        if w.sc["#trial"]: w.fn("trial/watch")
    return w
def kill(w,t):
    if w.foes and t%4==3: w.foes=0
w=run(start(),90,kill); print("normal      ",w.log); assert w.log==["wave 1","wave 2","wave 3","wave 4","WON"]
w=run(start(),8); w.there=0; w.loaded=False; run(w,6); w.there=1; run(w,2); w.loaded=True; run(w,20); print("gone 6 s    ",w.log); assert w.log==["wave 1"]
w=run(start(),8); w.loaded=False; run(w,3); w.loaded=True; run(w,20); print("rejoined    ",w.log); assert w.log==["wave 1"]
w=run(start(),8); w.there=0; run(w,12); print("left        ",w.log,"trial",w.sc["#trial"]); assert w.log==["wave 1"] and w.sc["#trial"]==0
w=run(start(),8); w.hard=0; w.foes=0; run(w,12); print("peaceful    ",w.log,"trial",w.sc["#trial"]); assert w.log==["wave 1","calm"] and w.sc["#trial"]==0
t=[i for i in range(1)]; w=start(); times=[]; run(w,60,lambda w,t:(kill(w,t),times.append((t,w.sc["#wave"],w.foes)))); gaps=[b[0] for a,b in zip(times,times[1:]) if a[1]!=b[1]]; print("waves start at second",gaps)
