import {Resvg} from '@resvg/resvg-js'
import fs from "node:fs"
const svg=fs.readFileSync("icons/lumen.svg","utf8").replace('<defs>','<rect width="64" height="64" rx="14" fill="#10242d"/><defs>')
const sizes=[16,24,32,48,64,128,256]
const out=sizes.map(width=>new Resvg(svg,{fitTo:{mode:"width",value:width}}).render().asPng())
const head=Buffer.alloc(6+16*out.length)
head.writeUInt16LE(1,2);head.writeUInt16LE(out.length,4)
let pos=head.length
out.forEach((png,k)=>{const n=6+k*16;head[n]=head[n+1]=sizes[k]%256;head.writeUInt16LE(1,n+4);head.writeUInt16LE(32,n+6);head.writeUInt32LE(png.length,n+8);head.writeUInt32LE(pos,n+12);pos+=png.length})
fs.writeFileSync("icons/icon.ico",Buffer.concat([head,...out]))
fs.writeFileSync("icons/icon.png",out.at(-1))
