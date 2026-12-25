package dev.lumen;
import java.nio.file.*;
import java.io.*;
import java.util.*;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.Executors;

public final class FrameMeter {
 static native long batch(long a,long b,long c,long d,long e,long f,long g,long h);
 private static int fill;
 private static final long[] group=new long[8];
 static long grouped(long x){
 group[fill++]=x;if(fill<8)return 0;fill=0;
 return batch(group[0],group[1],group[2],group[3],group[4],group[5],group[6],group[7]);
 }
 static native long sample(long nanos);
 private static final long[] frames=new long[256];
 private static int pos;
 private static long last,sum;
 private static final boolean nativeOK=load();
 private static final AtomicBoolean busy=new AtomicBoolean();
 private static final java.util.concurrent.ExecutorService writer=Executors.newSingleThreadExecutor(Thread.ofPlatform().daemon(true).factory());
 private static boolean load(){
 if(Boolean.getBoolean("lumen.javaOnly"))return false;
 try(var in=FrameMeter.class.getResourceAsStream("/lumen_frames.dll")){
 if(in==null)return false;
 Path dir=Files.createTempDirectory("lumen-fps-");
 Path file=dir.resolve("lumen_frames.dll");
 Files.copy(in,file);
 dir.toFile().deleteOnExit();file.toFile().deleteOnExit();
 System.load(file.toAbsolutePath().toString());return true;
 }catch(IOException|LinkageError|SecurityException ex){return false;}
 }
 static long javaSample(long ns){
 frames[pos++]=ns;
 if(pos!=256)return 0;
 pos=0;Arrays.sort(frames);return frames[253];
 }
 public static void frame(){
 long now=System.nanoTime(),dt=now-last;last=now;
 if(dt<=0||dt>2_000_000_000L)return;
 sum+=dt;
 long p=nativeOK?grouped(dt):javaSample(dt);
 if(p==0)return;
 long elapsed=sum;sum=0;
 if(busy.compareAndSet(false,true))writer.execute(()->{
 try{Files.writeString(Path.of("lumen-frames.txt"),String.format(Locale.ROOT,"%s | 256 frames | %.1f FPS | p99 %.2f ms",nativeOK?"Rust":"Java",256e9/elapsed,p/1e6));}
 catch(IOException ignored){}finally{busy.set(false);}
 });
 }
 static long trial(int mode,int count){
 long checksum=0;
 for(int k=0;k<count;k++){long x=5_000_000L+((k*127357L)%27_000_001L);checksum+=mode==2?grouped(x):mode==1?sample(x):javaSample(x);}
 return checksum;
 }
 public static void main(String[] args){
 if(!nativeOK)throw new IllegalStateException("DLL did not load");
 for(int k=0;k<256*1024;k++){long x=1+(k*1718273L)%80000000L;if(sample(x)!=javaSample(x))throw new AssertionError("mismatch "+k);}
 for(int k=0;k<256*1024;k++){long x=1+(k*1718273L)%80000000L;if(grouped(x)!=javaSample(x))throw new AssertionError("batch "+k);}
 final int n=256*4096;
 long[][] times=new long[3][9];
 for(int k=0;k<12;k++)for(int r=0;r<3;r++){int j=(r+k)%3;long start=System.nanoTime();long check=trial(j,n);long t=System.nanoTime()-start;if(check==0)throw new AssertionError();if(k>=3)times[j][k-3]=t;}
 for(int j=0;j<3;j++){Arrays.sort(times[j]);System.out.printf(Locale.ROOT,"%s median %.2f ns/frame%n",j==0?"Java":j==1?"Rust JNI":"Rust batch 8",times[j][4]/(double)n);}
 }
}
