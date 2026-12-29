"""Create a tiny real RGB PNG in the isolated test runner."""
import pathlib,struct,sys,zlib
def chunk(name,data):
    raw=name+data
    return struct.pack(">I",len(data))+raw+struct.pack(">I",zlib.crc32(raw)&0xffffffff)
rows=b"\0\xff\x00\x00\x00\xff\x00"+b"\0\x00\x00\xff\xff\xff\xff"
png=b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",struct.pack(">IIBBBBB",2,2,8,2,0,0,0))+chunk(b"IDAT",zlib.compress(rows))+chunk(b"IEND",b"")
pathlib.Path(sys.argv[1]).write_bytes(png)
