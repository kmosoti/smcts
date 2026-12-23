$( Classical propositional calculus from set.mm, comments removed.
   Public domain (CC0 1.0). Source: https://github.com/metamath/set.mm
   Commit: 414fbc0ee36be1d064987733f3fecfcd897c7f33. Everything before `minimp`.
   Regenerate with `smcts metamath extract`. Do not edit. $)
$c ( $.
$c ) $.
$c -> $.
$c -. $.
$c wff $.
$c |- $.
$c & $.
$c => $.
$v ph $.
$v ps $.
$v ch $.
$v th $.
$v ta $.
$v et $.
$v ze $.
$v si $.
$v rh $.
$v mu $.
$v la $.
$v ka $.
wph $f wff ph $.
wps $f wff ps $.
wch $f wff ch $.
wth $f wff th $.
wta $f wff ta $.
wet $f wff et $.
wze $f wff ze $.
wsi $f wff si $.
wrh $f wff rh $.
wmu $f wff mu $.
wla $f wff la $.
wka $f wff ka $.
${
idi.1 $e |- ph $.
idi $p |- ph $= ( ) B $.
$}
${
a1ii.1 $e |- ph $.
a1ii.2 $e |- ps $.
a1ii $p |- ph $= ( ) C $.
$}
wn $a wff -. ph $.
wi $a wff ( ph -> ps ) $.
${
min $e |- ph $.
maj $e |- ( ph -> ps ) $.
ax-mp $a |- ps $.
$}
ax-1 $a |- ( ph -> ( ps -> ph ) ) $.
ax-2 $a |- ( ( ph -> ( ps -> ch ) ) -> ( ( ph -> ps ) -> ( ph -> ch ) ) ) $.
ax-3 $a |- ( ( -. ph -> -. ps ) -> ( ps -> ph ) ) $.
${
mp2.1 $e |- ph $.
mp2.2 $e |- ps $.
mp2.3 $e |- ( ph -> ( ps -> ch ) ) $.
mp2 $p |- ch $= ( wi ax-mp ) BCEABCGDFHH $.
$}
${
mp2b.1 $e |- ph $.
mp2b.2 $e |- ( ph -> ps ) $.
mp2b.3 $e |- ( ps -> ch ) $.
mp2b $p |- ch $= ( ax-mp ) BCABDEGFG $.
$}
${
a1i.1 $e |- ph $.
a1i $p |- ( ps -> ph ) $= ( wi ax-1 ax-mp ) ABADCABEF $.
$}
${
2a1i.1 $e |- ph $.
2a1i $p |- ( ps -> ( ch -> ph ) ) $= ( wi a1i ) CAEBACDFF $.
$}
ax1w $p |- ( ph -> ( ps -> ( ch -> ps ) ) ) $= ( wi ax-1 a1i ) BCBDDABCEF $.
${
mp1i.1 $e |- ph $.
mp1i.2 $e |- ( ph -> ps ) $.
mp1i $p |- ( ch -> ps ) $= ( ax-mp a1i ) BCABDEFG $.
$}
${
a2i.1 $e |- ( ph -> ( ps -> ch ) ) $.
a2i $p |- ( ( ph -> ps ) -> ( ph -> ch ) ) $= ( wi ax-2 ax-mp ) ABCEEABEACEEDABCFG $.
$}
${
mpd.1 $e |- ( ph -> ps ) $.
mpd.2 $e |- ( ph -> ( ps -> ch ) ) $.
mpd $p |- ( ph -> ch ) $= ( wi a2i ax-mp ) ABFACFDABCEGH $.
$}
${
imim2i.1 $e |- ( ph -> ps ) $.
imim2i $p |- ( ( ch -> ph ) -> ( ch -> ps ) ) $= ( wi a1i a2i ) CABABECDFG $.
$}
${
syl.1 $e |- ( ph -> ps ) $.
syl.2 $e |- ( ps -> ch ) $.
syl $p |- ( ph -> ch ) $= ( wi a1i mpd ) ABCDBCFAEGH $.
$}
${
3syl.1 $e |- ( ph -> ps ) $.
3syl.2 $e |- ( ps -> ch ) $.
3syl.3 $e |- ( ch -> th ) $.
3syl $p |- ( ph -> th ) $= ( syl ) ACDABCEFHGH $.
$}
${
4syl.1 $e |- ( ph -> ps ) $.
4syl.2 $e |- ( ps -> ch ) $.
4syl.3 $e |- ( ch -> th ) $.
4syl.4 $e |- ( th -> ta ) $.
4syl $p |- ( ph -> ta ) $= ( 3syl syl ) ADEABCDFGHJIK $.
$}
${
mpi.1 $e |- ps $.
mpi.2 $e |- ( ph -> ( ps -> ch ) ) $.
mpi $p |- ( ph -> ch ) $= ( a1i mpd ) ABCBADFEG $.
$}
${
mpisyl.1 $e |- ( ph -> ps ) $.
mpisyl.2 $e |- ch $.
mpisyl.3 $e |- ( ps -> ( ch -> th ) ) $.
mpisyl $p |- ( ph -> th ) $= ( mpi syl ) ABDEBCDFGHI $.
$}
id $p |- ( ph -> ph ) $= ( wi ax-1 mpd ) AAABZAAACAECD $.
idALT $p |- ( ph -> ph ) $= ( wi ax-1 ax-2 ax-mp ) AAABZBZFAACAFABBGFBAFCAFADEE $.
idd $p |- ( ph -> ( ps -> ps ) ) $= ( wi id a1i ) BBCABDE $.
${
a1d.1 $e |- ( ph -> ps ) $.
a1d $p |- ( ph -> ( ch -> ps ) ) $= ( wi ax-1 syl ) ABCBEDBCFG $.
$}
${
2a1d.1 $e |- ( ph -> ps ) $.
2a1d $p |- ( ph -> ( ch -> ( th -> ps ) ) ) $= ( wi a1d ) ADBFCABDEGG $.
$}
${
a1i13.1 $e |- ( ps -> th ) $.
a1i13 $p |- ( ph -> ( ps -> ( ch -> th ) ) ) $= ( wi a1d a1i ) BCDFFABDCEGH $.
$}
2a1 $p |- ( ph -> ( ps -> ( ch -> ph ) ) ) $= ( id 2a1d ) AABCADE $.
${
a2d.1 $e |- ( ph -> ( ps -> ( ch -> th ) ) ) $.
a2d $p |- ( ph -> ( ( ps -> ch ) -> ( ps -> th ) ) ) $= ( wi ax-2 syl ) ABCDFFBCFBDFFEBCDGH $.
$}
${
sylcom.1 $e |- ( ph -> ( ps -> ch ) ) $.
sylcom.2 $e |- ( ps -> ( ch -> th ) ) $.
sylcom $p |- ( ph -> ( ps -> th ) ) $= ( wi a2i syl ) ABCGBDGEBCDFHI $.
$}
${
syl5com.1 $e |- ( ph -> ps ) $.
syl5com.2 $e |- ( ch -> ( ps -> th ) ) $.
syl5com $p |- ( ph -> ( ch -> th ) ) $= ( a1d sylcom ) ACBDABCEGFH $.
$}
${
com12.1 $e |- ( ph -> ( ps -> ch ) ) $.
com12 $p |- ( ps -> ( ph -> ch ) ) $= ( id syl5com ) BBACBEDF $.
$}
${
syl11.1 $e |- ( ph -> ( ps -> ch ) ) $.
syl11.2 $e |- ( th -> ph ) $.
syl11 $p |- ( ps -> ( th -> ch ) ) $= ( wi syl com12 ) DBCDABCGFEHI $.
$}
${
syl5.1 $e |- ( ph -> ps ) $.
syl5.2 $e |- ( ch -> ( ps -> th ) ) $.
syl5 $p |- ( ch -> ( ph -> th ) ) $= ( syl5com com12 ) ACDABCDEFGH $.
$}
${
syl6.1 $e |- ( ph -> ( ps -> ch ) ) $.
syl6.2 $e |- ( ch -> th ) $.
syl6 $p |- ( ph -> ( ps -> th ) ) $= ( wi a1i sylcom ) ABCDECDGBFHI $.
$}
${
syl56.1 $e |- ( ph -> ps ) $.
syl56.2 $e |- ( ch -> ( ps -> th ) ) $.
syl56.3 $e |- ( th -> ta ) $.
syl56 $p |- ( ch -> ( ph -> ta ) ) $= ( syl6 syl5 ) ABCEFCBDEGHIJ $.
$}
${
syl6com.1 $e |- ( ph -> ( ps -> ch ) ) $.
syl6com.2 $e |- ( ch -> th ) $.
syl6com $p |- ( ps -> ( ph -> th ) ) $= ( syl6 com12 ) ABDABCDEFGH $.
$}
${
mpcom.1 $e |- ( ps -> ph ) $.
mpcom.2 $e |- ( ph -> ( ps -> ch ) ) $.
mpcom $p |- ( ps -> ch ) $= ( com12 mpd ) BACDABCEFG $.
$}
${
syli.1 $e |- ( ps -> ( ph -> ch ) ) $.
syli.2 $e |- ( ch -> ( ph -> th ) ) $.
syli $p |- ( ps -> ( ph -> th ) ) $= ( com12 sylcom ) BACDECADFGH $.
$}
${
syl2im.1 $e |- ( ph -> ps ) $.
syl2im.2 $e |- ( ch -> th ) $.
syl2im.3 $e |- ( ps -> ( th -> ta ) ) $.
syl2im $p |- ( ph -> ( ch -> ta ) ) $= ( wi syl5 syl ) ABCEIFCDBEGHJK $.
syl2imc $p |- ( ch -> ( ph -> ta ) ) $= ( syl2im com12 ) ACEABCDEFGHIJ $.
$}
pm2.27 $p |- ( ph -> ( ( ph -> ps ) -> ps ) ) $= ( wi id com12 ) ABCZABFDE $.
${
mpdd.1 $e |- ( ph -> ( ps -> ch ) ) $.
mpdd.2 $e |- ( ph -> ( ps -> ( ch -> th ) ) ) $.
mpdd $p |- ( ph -> ( ps -> th ) ) $= ( wi a2d mpd ) ABCGBDGEABCDFHI $.
$}
${
mpid.1 $e |- ( ph -> ch ) $.
mpid.2 $e |- ( ph -> ( ps -> ( ch -> th ) ) ) $.
mpid $p |- ( ph -> ( ps -> th ) ) $= ( a1d mpdd ) ABCDACBEGFH $.
$}
${
mpdi.1 $e |- ( ps -> ch ) $.
mpdi.2 $e |- ( ph -> ( ps -> ( ch -> th ) ) ) $.
mpdi $p |- ( ph -> ( ps -> th ) ) $= ( wi a1i mpdd ) ABCDBCGAEHFI $.
$}
${
mpii.1 $e |- ch $.
mpii.2 $e |- ( ph -> ( ps -> ( ch -> th ) ) ) $.
mpii $p |- ( ph -> ( ps -> th ) ) $= ( a1i mpdi ) ABCDCBEGFH $.
$}
${
syld.1 $e |- ( ph -> ( ps -> ch ) ) $.
syld.2 $e |- ( ph -> ( ch -> th ) ) $.
syld $p |- ( ph -> ( ps -> th ) ) $= ( wi a1d mpdd ) ABCDEACDGBFHI $.
syldc $p |- ( ps -> ( ph -> th ) ) $= ( syld com12 ) ABDABCDEFGH $.
$}
${
mp2d.1 $e |- ( ph -> ps ) $.
mp2d.2 $e |- ( ph -> ch ) $.
mp2d.3 $e |- ( ph -> ( ps -> ( ch -> th ) ) ) $.
mp2d $p |- ( ph -> th ) $= ( mpid mpd ) ABDEABCDFGHI $.
$}
${
a1dd.1 $e |- ( ph -> ( ps -> ch ) ) $.
a1dd $p |- ( ph -> ( ps -> ( th -> ch ) ) ) $= ( wi ax-1 syl6 ) ABCDCFECDGH $.
$}
${
2a1dd.1 $e |- ( ph -> ( ps -> ch ) ) $.
2a1dd $p |- ( ph -> ( ps -> ( th -> ( ta -> ch ) ) ) ) $= ( wi a1dd ) ABECGDABCEFHH $.
$}
${
pm2.43i.1 $e |- ( ph -> ( ph -> ps ) ) $.
pm2.43i $p |- ( ph -> ps ) $= ( id mpd ) AABADCE $.
$}
${
pm2.43d.1 $e |- ( ph -> ( ps -> ( ps -> ch ) ) ) $.
pm2.43d $p |- ( ph -> ( ps -> ch ) ) $= ( id mpdi ) ABBCBEDF $.
$}
${
pm2.43a.1 $e |- ( ps -> ( ph -> ( ps -> ch ) ) ) $.
pm2.43a $p |- ( ps -> ( ph -> ch ) ) $= ( id mpid ) BABCBEDF $.
$}
${
pm2.43b.1 $e |- ( ps -> ( ph -> ( ps -> ch ) ) ) $.
pm2.43b $p |- ( ph -> ( ps -> ch ) ) $= ( pm2.43a com12 ) BACABCDEF $.
$}
pm2.43 $p |- ( ( ph -> ( ph -> ps ) ) -> ( ph -> ps ) ) $= ( wi pm2.27 a2i ) AABCBABDE $.
${
imim2d.1 $e |- ( ph -> ( ps -> ch ) ) $.
imim2d $p |- ( ph -> ( ( th -> ps ) -> ( th -> ch ) ) ) $= ( wi a1d a2d ) ADBCABCFDEGH $.
$}
imim2 $p |- ( ( ph -> ps ) -> ( ( ch -> ph ) -> ( ch -> ps ) ) ) $= ( wi id imim2d ) ABDZABCGEF $.
${
embantd.1 $e |- ( ph -> ps ) $.
embantd.2 $e |- ( ph -> ( ch -> th ) ) $.
embantd $p |- ( ph -> ( ( ps -> ch ) -> th ) ) $= ( wi imim2d mpid ) ABCGBDEACDBFHI $.
$}
${
3syld.1 $e |- ( ph -> ( ps -> ch ) ) $.
3syld.2 $e |- ( ph -> ( ch -> th ) ) $.
3syld.3 $e |- ( ph -> ( th -> ta ) ) $.
3syld $p |- ( ph -> ( ps -> ta ) ) $= ( syld ) ABDEABCDFGIHI $.
$}
${
sylsyld.1 $e |- ( ph -> ps ) $.
sylsyld.2 $e |- ( ph -> ( ch -> th ) ) $.
sylsyld.3 $e |- ( ps -> ( th -> ta ) ) $.
sylsyld $p |- ( ph -> ( ch -> ta ) ) $= ( wi syl syld ) ACDEGABDEIFHJK $.
$}
${
imim12i.1 $e |- ( ph -> ps ) $.
imim12i.2 $e |- ( ch -> th ) $.
imim12i $p |- ( ( ps -> ch ) -> ( ph -> th ) ) $= ( wi imim2i syl5 ) ABBCGDECDBFHI $.
$}
${
imim1i.1 $e |- ( ph -> ps ) $.
imim1i $p |- ( ( ps -> ch ) -> ( ph -> ch ) ) $= ( id imim12i ) ABCCDCEF $.
$}
${
imim3i.1 $e |- ( ph -> ( ps -> ch ) ) $.
imim3i $p |- ( ( th -> ph ) -> ( ( th -> ps ) -> ( th -> ch ) ) ) $= ( wi imim2i a2d ) DAFDBCABCFDEGH $.
$}
${
sylc.1 $e |- ( ph -> ps ) $.
sylc.2 $e |- ( ph -> ch ) $.
sylc.3 $e |- ( ps -> ( ch -> th ) ) $.
sylc $p |- ( ph -> th ) $= ( syl2im pm2.43i ) ADABACDEFGHI $.
$}
${
syl3c.1 $e |- ( ph -> ps ) $.
syl3c.2 $e |- ( ph -> ch ) $.
syl3c.3 $e |- ( ph -> th ) $.
syl3c.4 $e |- ( ps -> ( ch -> ( th -> ta ) ) ) $.
syl3c $p |- ( ph -> ta ) $= ( wi sylc mpd ) ADEHABCDEJFGIKL $.
$}
${
syl6mpi.1 $e |- ( ph -> ( ps -> ch ) ) $.
syl6mpi.2 $e |- th $.
syl6mpi.3 $e |- ( ch -> ( th -> ta ) ) $.
syl6mpi $p |- ( ph -> ( ps -> ta ) ) $= ( mpi syl6 ) ABCEFCDEGHIJ $.
$}
${
mpsyl.1 $e |- ph $.
mpsyl.2 $e |- ( ps -> ch ) $.
mpsyl.3 $e |- ( ph -> ( ch -> th ) ) $.
mpsyl $p |- ( ps -> th ) $= ( a1i sylc ) BACDABEHFGI $.
$}
${
mpsylsyld.1 $e |- ph $.
mpsylsyld.2 $e |- ( ps -> ( ch -> th ) ) $.
mpsylsyld.3 $e |- ( ph -> ( th -> ta ) ) $.
mpsylsyld $p |- ( ps -> ( ch -> ta ) ) $= ( a1i sylsyld ) BACDEABFIGHJ $.
$}
${
syl6c.1 $e |- ( ph -> ( ps -> ch ) ) $.
syl6c.2 $e |- ( ph -> ( ps -> th ) ) $.
syl6c.3 $e |- ( ch -> ( th -> ta ) ) $.
syl6c $p |- ( ph -> ( ps -> ta ) ) $= ( wi syl6 mpdd ) ABDEGABCDEIFHJK $.
$}
${
syl6ci.1 $e |- ( ph -> ( ps -> ch ) ) $.
syl6ci.2 $e |- ( ph -> th ) $.
syl6ci.3 $e |- ( ch -> ( th -> ta ) ) $.
syl6ci $p |- ( ph -> ( ps -> ta ) ) $= ( a1d syl6c ) ABCDEFADBGIHJ $.
$}
${
syldd.1 $e |- ( ph -> ( ps -> ( ch -> th ) ) ) $.
syldd.2 $e |- ( ph -> ( ps -> ( th -> ta ) ) ) $.
syldd $p |- ( ph -> ( ps -> ( ch -> ta ) ) ) $= ( wi imim2 syl6c ) ABDEHCDHCEHGFDECIJ $.
$}
${
syl5d.1 $e |- ( ph -> ( ps -> ch ) ) $.
syl5d.2 $e |- ( ph -> ( th -> ( ch -> ta ) ) ) $.
syl5d $p |- ( ph -> ( th -> ( ps -> ta ) ) ) $= ( wi a1d syldd ) ADBCEABCHDFIGJ $.
$}
${
syl7.1 $e |- ( ph -> ps ) $.
syl7.2 $e |- ( ch -> ( th -> ( ps -> ta ) ) ) $.
syl7 $p |- ( ch -> ( th -> ( ph -> ta ) ) ) $= ( wi a1i syl5d ) CABDEABHCFIGJ $.
$}
${
syl6d.1 $e |- ( ph -> ( ps -> ( ch -> th ) ) ) $.
syl6d.2 $e |- ( ph -> ( th -> ta ) ) $.
syl6d $p |- ( ph -> ( ps -> ( ch -> ta ) ) ) $= ( wi a1d syldd ) ABCDEFADEHBGIJ $.
$}
${
syl8.1 $e |- ( ph -> ( ps -> ( ch -> th ) ) ) $.
syl8.2 $e |- ( th -> ta ) $.
syl8 $p |- ( ph -> ( ps -> ( ch -> ta ) ) ) $= ( wi a1i syl6d ) ABCDEFDEHAGIJ $.
$}
${
syl9.1 $e |- ( ph -> ( ps -> ch ) ) $.
syl9.2 $e |- ( th -> ( ch -> ta ) ) $.
syl9 $p |- ( ph -> ( th -> ( ps -> ta ) ) ) $= ( wi a1i syl5d ) ABCDEFDCEHHAGIJ $.
$}
${
syl9r.1 $e |- ( ph -> ( ps -> ch ) ) $.
syl9r.2 $e |- ( th -> ( ch -> ta ) ) $.
syl9r $p |- ( th -> ( ph -> ( ps -> ta ) ) ) $= ( wi syl9 com12 ) ADBEHABCDEFGIJ $.
$}
${
syl10.1 $e |- ( ph -> ( ps -> ch ) ) $.
syl10.2 $e |- ( ph -> ( ps -> ( th -> ta ) ) ) $.
syl10.3 $e |- ( ch -> ( ta -> et ) ) $.
syl10 $p |- ( ph -> ( ps -> ( th -> et ) ) ) $= ( wi syl6 syldd ) ABDEFHABCEFJGIKL $.
$}
${
a1ddd.1 $e |- ( ph -> ( ps -> ( ch -> ta ) ) ) $.
a1ddd $p |- ( ph -> ( ps -> ( ch -> ( th -> ta ) ) ) ) $= ( wi ax-1 syl8 ) ABCEDEGFEDHI $.
$}
${
imim12d.1 $e |- ( ph -> ( ps -> ch ) ) $.
imim12d.2 $e |- ( ph -> ( th -> ta ) ) $.
imim12d $p |- ( ph -> ( ( ch -> th ) -> ( ps -> ta ) ) ) $= ( wi imim2d syl5d ) ABCCDHEFADECGIJ $.
$}
${
imim1d.1 $e |- ( ph -> ( ps -> ch ) ) $.
imim1d $p |- ( ph -> ( ( ch -> th ) -> ( ps -> th ) ) ) $= ( idd imim12d ) ABCDDEADFG $.
$}
imim1 $p |- ( ( ph -> ps ) -> ( ( ps -> ch ) -> ( ph -> ch ) ) ) $= ( wi id imim1d ) ABDZABCGEF $.
pm2.83 $p |- ( ( ph -> ( ps -> ch ) ) -> ( ( ph -> ( ch -> th ) ) -> ( ph -> ( ps -> th ) ) ) ) $= ( wi imim1 imim3i ) BCECDEBDEABCDFG $.
peirceroll $p |- ( ( ( ( ph -> ps ) -> ph ) -> ph ) -> ( ( ( ph -> ps ) -> ch ) -> ( ( ch -> ph ) -> ph ) ) ) $= ( wi imim1 id syl9r ) ABDZCDCADHADZIADZAHCAEJFG $.
${
com3.1 $e |- ( ph -> ( ps -> ( ch -> th ) ) ) $.
com23 $p |- ( ph -> ( ch -> ( ps -> th ) ) ) $= ( wi pm2.27 syl9 ) ABCDFCDECDGH $.
com3r $p |- ( ch -> ( ph -> ( ps -> th ) ) ) $= ( wi com23 com12 ) ACBDFABCDEGH $.
com13 $p |- ( ch -> ( ps -> ( ph -> th ) ) ) $= ( com3r com23 ) CABDABCDEFG $.
com3l $p |- ( ps -> ( ch -> ( ph -> th ) ) ) $= ( com3r ) CABDABCDEFF $.
$}
pm2.04 $p |- ( ( ph -> ( ps -> ch ) ) -> ( ps -> ( ph -> ch ) ) ) $= ( wi id com23 ) ABCDDZABCGEF $.
${
com4.1 $e |- ( ph -> ( ps -> ( ch -> ( th -> ta ) ) ) ) $.
com34 $p |- ( ph -> ( ps -> ( th -> ( ch -> ta ) ) ) ) $= ( wi pm2.04 syl6 ) ABCDEGGDCEGGFCDEHI $.
com4l $p |- ( ps -> ( ch -> ( th -> ( ph -> ta ) ) ) ) $= ( wi com3l com34 ) BCADEABCDEGFHI $.
com4t $p |- ( ch -> ( th -> ( ph -> ( ps -> ta ) ) ) ) $= ( com4l ) BCDAEABCDEFGG $.
com4r $p |- ( th -> ( ph -> ( ps -> ( ch -> ta ) ) ) ) $= ( com4t com4l ) CDABEABCDEFGH $.
com24 $p |- ( ph -> ( th -> ( ch -> ( ps -> ta ) ) ) ) $= ( wi com4t com13 ) CDABEGABCDEFHI $.
com14 $p |- ( th -> ( ps -> ( ch -> ( ph -> ta ) ) ) ) $= ( wi com4l com3r ) BCDAEGABCDEFHI $.
$}
${
com5.1 $e |- ( ph -> ( ps -> ( ch -> ( th -> ( ta -> et ) ) ) ) ) $.
com45 $p |- ( ph -> ( ps -> ( ch -> ( ta -> ( th -> et ) ) ) ) ) $= ( wi pm2.04 syl8 ) ABCDEFHHEDFHHGDEFIJ $.
com35 $p |- ( ph -> ( ps -> ( ta -> ( th -> ( ch -> et ) ) ) ) ) $= ( wi com34 com45 ) ABDECFHABDCEFABCDEFHGIJI $.
com25 $p |- ( ph -> ( ta -> ( ch -> ( th -> ( ps -> et ) ) ) ) ) $= ( wi com24 com45 ) ADCEBFHADCBEFABCDEFHGIJI $.
com5l $p |- ( ps -> ( ch -> ( th -> ( ta -> ( ph -> et ) ) ) ) ) $= ( wi com4l com45 ) BCDAEFABCDEFHGIJ $.
com15 $p |- ( ta -> ( ps -> ( ch -> ( th -> ( ph -> et ) ) ) ) ) $= ( wi com5l com4r ) BCDEAFHABCDEFGIJ $.
com52l $p |- ( ch -> ( th -> ( ta -> ( ph -> ( ps -> et ) ) ) ) ) $= ( com5l ) BCDEAFABCDEFGHH $.
com52r $p |- ( th -> ( ta -> ( ph -> ( ps -> ( ch -> et ) ) ) ) ) $= ( com52l com5l ) CDEABFABCDEFGHI $.
com5r $p |- ( ta -> ( ph -> ( ps -> ( ch -> ( th -> et ) ) ) ) ) $= ( com52l ) CDEABFABCDEFGHH $.
$}
imim12 $p |- ( ( ph -> ps ) -> ( ( ch -> th ) -> ( ( ps -> ch ) -> ( ph -> th ) ) ) ) $= ( wi imim2 imim1 syl9r ) CDEBCEBDEABEADECDBFABDGH $.
jarr $p |- ( ( ( ph -> ps ) -> ch ) -> ( ps -> ch ) ) $= ( wi ax-1 imim1i ) BABDCBAEF $.
${
jarri.1 $e |- ( ( ph -> ps ) -> ch ) $.
jarri $p |- ( ps -> ch ) $= ( wi ax-1 syl ) BABECBAFDG $.
$}
${
pm2.86d.1 $e |- ( ph -> ( ( ps -> ch ) -> ( ps -> th ) ) ) $.
pm2.86d $p |- ( ph -> ( ps -> ( ch -> th ) ) ) $= ( wi ax-1 syl5 com23 ) ACBDCBCFABDFCBGEHI $.
$}
pm2.86 $p |- ( ( ( ph -> ps ) -> ( ph -> ch ) ) -> ( ph -> ( ps -> ch ) ) ) $= ( wi id pm2.86d ) ABDACDDZABCGEF $.
${
pm2.86i.1 $e |- ( ( ph -> ps ) -> ( ph -> ch ) ) $.
pm2.86i $p |- ( ph -> ( ps -> ch ) ) $= ( wi jarri com12 ) BACABACEDFG $.
$}
loolin $p |- ( ( ( ph -> ps ) -> ( ps -> ph ) ) -> ( ps -> ph ) ) $= ( wi jarr pm2.43d ) ABCBACZCBAABFDE $.
loowoz $p |- ( ( ( ph -> ps ) -> ( ph -> ch ) ) -> ( ( ps -> ph ) -> ( ps -> ch ) ) ) $= ( wi jarr a2d ) ABDACDZDBACABGEF $.
con4 $p |- ( ( -. ph -> -. ps ) -> ( ps -> ph ) ) $= ( ax-3 ) ABC $.
${
con4i.1 $e |- ( -. ph -> -. ps ) $.
con4i $p |- ( ps -> ph ) $= ( wn wi con4 ax-mp ) ADBDEBAECABFG $.
$}
${
con4d.1 $e |- ( ph -> ( -. ps -> -. ch ) ) $.
con4d $p |- ( ph -> ( ch -> ps ) ) $= ( wn wi con4 syl ) ABECEFCBFDBCGH $.
$}
${
mt4.1 $e |- ph $.
mt4.2 $e |- ( -. ps -> -. ph ) $.
mt4 $p |- ps $= ( con4i ax-mp ) ABCBADEF $.
$}
${
mt4d.1 $e |- ( ph -> ps ) $.
mt4d.2 $e |- ( ph -> ( -. ch -> -. ps ) ) $.
mt4d $p |- ( ph -> ch ) $= ( con4d mpd ) ABCDACBEFG $.
$}
${
mt4i.1 $e |- ch $.
mt4i.2 $e |- ( ph -> ( -. ps -> -. ch ) ) $.
mt4i $p |- ( ph -> ps ) $= ( a1i mt4d ) ACBCADFEG $.
$}
${
pm2.21i.1 $e |- -. ph $.
pm2.21i $p |- ( ph -> ps ) $= ( wn a1i con4i ) BAADBDCEF $.
$}
${
pm2.24ii.1 $e |- ph $.
pm2.24ii.2 $e |- -. ph $.
pm2.24ii $p |- ps $= ( pm2.21i ax-mp ) ABCABDEF $.
$}
${
pm2.21d.1 $e |- ( ph -> -. ps ) $.
pm2.21d $p |- ( ph -> ( ps -> ch ) ) $= ( wn a1d con4d ) ACBABECEDFG $.
$}
${
pm2.21ddALT.1 $e |- ( ph -> ps ) $.
pm2.21ddALT.2 $e |- ( ph -> -. ps ) $.
pm2.21ddALT $p |- ( ph -> ch ) $= ( pm2.21d mpd ) ABCDABCEFG $.
$}
pm2.21 $p |- ( -. ph -> ( ph -> ps ) ) $= ( wn id pm2.21d ) ACZABFDE $.
pm2.24 $p |- ( ph -> ( -. ph -> ps ) ) $= ( wn pm2.21 com12 ) ACABABDE $.
jarl $p |- ( ( ( ph -> ps ) -> ch ) -> ( -. ph -> ch ) ) $= ( wn wi pm2.21 imim1i ) ADABECABFG $.
${
jarli.1 $e |- ( ( ph -> ps ) -> ch ) $.
jarli $p |- ( -. ph -> ch ) $= ( wn wi pm2.21 syl ) AEABFCABGDH $.
$}
${
pm2.18d.1 $e |- ( ph -> ( -. ps -> ps ) ) $.
pm2.18d $p |- ( ph -> ps ) $= ( id wn pm2.21 sylcom mt4d ) AABADABEBAEZCBIFGH $.
$}
pm2.18 $p |- ( ( -. ph -> ph ) -> ph ) $= ( wn wi id pm2.18d ) ABACZAFDE $.
${
pm2.18i.1 $e |- ( -. ph -> ph ) $.
pm2.18i $p |- ph $= ( wn wi pm2.18 ax-mp ) ACADABAEF $.
$}
notnotr $p |- ( -. -. ph -> ph ) $= ( wn pm2.18 jarli ) ABAAACD $.
${
notnotri.1 $e |- -. -. ph $.
notnotri $p |- ph $= ( wn pm2.21i mt4 ) ACZCZABFGCBDE $.
notnotriALT $p |- ph $= ( wn pm2.21i pm2.18i ) AACABDE $.
$}
${
notnotrd.1 $e |- ( ph -> -. -. ps ) $.
notnotrd $p |- ( ph -> ps ) $= ( wn notnotr syl ) ABDDBCBEF $.
$}
${
con2d.1 $e |- ( ph -> ( ps -> -. ch ) ) $.
con2d $p |- ( ph -> ( ch -> -. ps ) ) $= ( wn notnotr syl5 con4d ) ABEZCIEBACEBFDGH $.
$}
con2 $p |- ( ( ph -> -. ps ) -> ( ps -> -. ph ) ) $= ( wn wi id con2d ) ABCDZABGEF $.
${
mt2d.1 $e |- ( ph -> ch ) $.
mt2d.2 $e |- ( ph -> ( ps -> -. ch ) ) $.
mt2d $p |- ( ph -> -. ps ) $= ( wn con2d mpd ) ACBFDABCEGH $.
$}
${
mt2i.1 $e |- ch $.
mt2i.2 $e |- ( ph -> ( ps -> -. ch ) ) $.
mt2i $p |- ( ph -> -. ps ) $= ( a1i mt2d ) ABCCADFEG $.
$}
${
nsyl3.1 $e |- ( ph -> -. ps ) $.
nsyl3.2 $e |- ( ch -> ps ) $.
nsyl3 $p |- ( ch -> -. ph ) $= ( wn wi a1i mt2d ) CABEABFGCDHI $.
$}
${
con2i.a $e |- ( ph -> -. ps ) $.
con2i $p |- ( ps -> -. ph ) $= ( id nsyl3 ) ABBCBDE $.
$}
${
nsyl.1 $e |- ( ph -> -. ps ) $.
nsyl.2 $e |- ( ch -> ps ) $.
nsyl $p |- ( ph -> -. ch ) $= ( nsyl3 con2i ) CAABCDEFG $.
$}
${
nsyl2.1 $e |- ( ph -> -. ps ) $.
nsyl2.2 $e |- ( -. ch -> ps ) $.
nsyl2 $p |- ( ph -> ch ) $= ( wn nsyl3 con4i ) CAABCFDEGH $.
$}
notnot $p |- ( ph -> -. -. ph ) $= ( wn id con2i ) ABZAECD $.
${
notnoti.1 $e |- ph $.
notnoti $p |- -. -. ph $= ( wn notnot ax-mp ) AACCBADE $.
$}
${
notnotd.1 $e |- ( ph -> ps ) $.
notnotd $p |- ( ph -> -. -. ps ) $= ( wn notnot syl ) ABBDDCBEF $.
$}
${
con1d.1 $e |- ( ph -> ( -. ps -> ch ) ) $.
con1d $p |- ( ph -> ( -. ch -> ps ) ) $= ( wn notnot syl6 con4d ) ABCEZABECIEDCFGH $.
$}
con1 $p |- ( ( -. ph -> ps ) -> ( -. ps -> ph ) ) $= ( wn wi id con1d ) ACBDZABGEF $.
${
con1i.1 $e |- ( -. ph -> ps ) $.
con1i $p |- ( -. ps -> ph ) $= ( wn id nsyl2 ) BDZBAGECF $.
$}
${
mt3d.1 $e |- ( ph -> -. ch ) $.
mt3d.2 $e |- ( ph -> ( -. ps -> ch ) ) $.
mt3d $p |- ( ph -> ps ) $= ( wn con1d mpd ) ACFBDABCEGH $.
$}
${
mt3i.1 $e |- -. ch $.
mt3i.2 $e |- ( ph -> ( -. ps -> ch ) ) $.
mt3i $p |- ( ph -> ps ) $= ( wn a1i mt3d ) ABCCFADGEH $.
$}
${
pm2.24i.1 $e |- ph $.
pm2.24i $p |- ( -. ph -> ps ) $= ( wn a1i con1i ) BAABDCEF $.
$}
${
pm2.24d.1 $e |- ( ph -> ps ) $.
pm2.24d $p |- ( ph -> ( -. ps -> ch ) ) $= ( wn a1d con1d ) ACBABCEDFG $.
$}
${
con3d.1 $e |- ( ph -> ( ps -> ch ) ) $.
con3d $p |- ( ph -> ( -. ch -> -. ps ) ) $= ( wn notnotr syl5 con1d ) ABEZCIEBACBFDGH $.
$}
con3 $p |- ( ( ph -> ps ) -> ( -. ps -> -. ph ) ) $= ( wi id con3d ) ABCZABFDE $.
${
con3i.a $e |- ( ph -> ps ) $.
con3i $p |- ( -. ps -> -. ph ) $= ( wn id nsyl ) BDZBAGECF $.
$}
${
con3rr3.1 $e |- ( ph -> ( ps -> ch ) ) $.
con3rr3 $p |- ( -. ch -> ( ph -> -. ps ) ) $= ( wn con3d com12 ) ACEBEABCDFG $.
$}
${
nsyld.1 $e |- ( ph -> ( ps -> -. ch ) ) $.
nsyld.2 $e |- ( ph -> ( ta -> ch ) ) $.
nsyld $p |- ( ph -> ( ps -> -. ta ) ) $= ( wn con3d syld ) ABCGDGEADCFHI $.
$}
${
nsyli.1 $e |- ( ph -> ( ps -> ch ) ) $.
nsyli.2 $e |- ( th -> -. ch ) $.
nsyli $p |- ( ph -> ( th -> -. ps ) ) $= ( wn con3d syl5 ) DCGABGFABCEHI $.
$}
${
nsyl4.1 $e |- ( ph -> ps ) $.
nsyl4.2 $e |- ( -. ph -> ch ) $.
nsyl4 $p |- ( -. ch -> ps ) $= ( wn con1i syl ) CFABACEGDH $.
nsyl5 $p |- ( -. ps -> ch ) $= ( nsyl4 con1i ) CBABCDEFG $.
$}
pm3.2im $p |- ( ph -> ( ps -> -. ( ph -> -. ps ) ) ) $= ( wn wi pm2.27 con2d ) AABCZDBAGEF $.
${
jc.1 $e |- ( ph -> ps ) $.
jc.2 $e |- ( ph -> ch ) $.
jc $p |- ( ph -> -. ( ps -> -. ch ) ) $= ( wn wi pm3.2im sylc ) ABCBCFGFDEBCHI $.
$}
jcn $p |- ( ph -> ( -. ps -> -. ( ph -> ps ) ) ) $= ( wi pm2.27 con3d ) AABCBABDE $.
${
jcnd.1 $e |- ( ph -> ps ) $.
jcnd.2 $e |- ( ph -> -. ch ) $.
jcnd $p |- ( ph -> -. ( ps -> ch ) ) $= ( wn wi jcn sylc ) ABCFBCGFDEBCHI $.
$}
${
impi.1 $e |- ( ph -> ( ps -> ch ) ) $.
impi $p |- ( -. ( ph -> -. ps ) -> ch ) $= ( wn wi con3rr3 con1i ) CABEFABCDGH $.
$}
${
expi.1 $e |- ( -. ( ph -> -. ps ) -> ch ) $.
expi $p |- ( ph -> ( ps -> ch ) ) $= ( wn wi pm3.2im syl6 ) ABABEFECABGDH $.
$}
simprim $p |- ( -. ( ph -> -. ps ) -> ps ) $= ( idd impi ) ABBABCD $.
simplim $p |- ( -. ( ph -> ps ) -> ph ) $= ( wi pm2.21 con1i ) AABCABDE $.
pm2.5g $p |- ( -. ( ph -> ps ) -> ( -. ph -> ch ) ) $= ( wi wn simplim pm2.24d ) ABDEACABFG $.
pm2.5 $p |- ( -. ( ph -> ps ) -> ( -. ph -> ps ) ) $= ( pm2.5g ) ABBC $.
conax1 $p |- ( -. ( ph -> ps ) -> -. ps ) $= ( wi ax-1 con3i ) BABCBADE $.
conax1k $p |- ( -. ( ph -> ps ) -> ( ch -> -. ps ) ) $= ( wi wn conax1 a1d ) ABDEBECABFG $.
pm2.51 $p |- ( -. ( ph -> ps ) -> ( ph -> -. ps ) ) $= ( conax1k ) ABAC $.
pm2.52 $p |- ( -. ( ph -> ps ) -> ( -. ph -> -. ps ) ) $= ( wn conax1k ) ABACD $.
pm2.521g $p |- ( -. ( ph -> ps ) -> ( ps -> ch ) ) $= ( wi wn conax1 pm2.21d ) ABDEBCABFG $.
pm2.521g2 $p |- ( -. ( ph -> ps ) -> ( ch -> ph ) ) $= ( wi wn simplim a1d ) ABDEACABFG $.
pm2.521 $p |- ( -. ( ph -> ps ) -> ( ps -> ph ) ) $= ( pm2.521g ) ABAC $.
expt $p |- ( ( -. ( ph -> -. ps ) -> ch ) -> ( ph -> ( ps -> ch ) ) ) $= ( wn wi pm3.2im id syl9r ) ABABDEDZICEZCABFJGH $.
exptOLD $p |- ( ( -. ( ph -> -. ps ) -> ch ) -> ( ph -> ( ps -> ch ) ) ) $= ( wn wi pm3.2im imim1d com12 ) AABDEDZCEBCEABICABFGH $.
impt $p |- ( ( ph -> ( ps -> ch ) ) -> ( -. ( ph -> -. ps ) -> ch ) ) $= ( wi wn simprim simplim imim1i mpdi ) ABCDZDABEZDEZBCABFLAJAKGHI $.
${
pm2.61d.1 $e |- ( ph -> ( ps -> ch ) ) $.
pm2.61d.2 $e |- ( ph -> ( -. ps -> ch ) ) $.
pm2.61d $p |- ( ph -> ch ) $= ( wn con1d syld pm2.18d ) ACACFBCABCEGDHI $.
$}
${
pm2.61d1.1 $e |- ( ph -> ( ps -> ch ) ) $.
pm2.61d1.2 $e |- ( -. ps -> ch ) $.
pm2.61d1 $p |- ( ph -> ch ) $= ( wn wi a1i pm2.61d ) ABCDBFCGAEHI $.
$}
${
pm2.61d2.1 $e |- ( ph -> ( -. ps -> ch ) ) $.
pm2.61d2.2 $e |- ( ps -> ch ) $.
pm2.61d2 $p |- ( ph -> ch ) $= ( wi a1i pm2.61d ) ABCBCFAEGDH $.
$}
${
pm2.61i.1 $e |- ( ph -> ps ) $.
pm2.61i.2 $e |- ( -. ph -> ps ) $.
pm2.61i $p |- ps $= ( nsyl4 pm2.18i ) BABBCDEF $.
$}
${
pm2.61ii.1 $e |- ( -. ph -> ( -. ps -> ch ) ) $.
pm2.61ii.2 $e |- ( ph -> ch ) $.
pm2.61ii.3 $e |- ( ps -> ch ) $.
pm2.61ii $p |- ch $= ( wn pm2.61d2 pm2.61i ) ACEAGBCDFHI $.
$}
${
pm2.61nii.1 $e |- ( ph -> ( ps -> ch ) ) $.
pm2.61nii.2 $e |- ( -. ph -> ch ) $.
pm2.61nii.3 $e |- ( -. ps -> ch ) $.
pm2.61nii $p |- ch $= ( pm2.61d1 pm2.61i ) ACABCDFGEH $.
$}
${
pm2.61iii.1 $e |- ( -. ph -> ( -. ps -> ( -. ch -> th ) ) ) $.
pm2.61iii.2 $e |- ( ph -> th ) $.
pm2.61iii.3 $e |- ( ps -> th ) $.
pm2.61iii.4 $e |- ( ch -> th ) $.
pm2.61iii $p |- th $= ( wn wi a1d pm2.61ii pm2.61i ) CDHABCIZDJEADNFKBDNGKLM $.
$}
${
ja.1 $e |- ( -. ph -> ch ) $.
ja.2 $e |- ( ps -> ch ) $.
ja $p |- ( ( ph -> ps ) -> ch ) $= ( wi imim2i pm2.61d1 ) ABFACBCAEGDH $.
$}
${
jad.1 $e |- ( ph -> ( -. ps -> th ) ) $.
jad.2 $e |- ( ph -> ( ch -> th ) ) $.
jad $p |- ( ph -> ( ( ps -> ch ) -> th ) ) $= ( wi wn com12 ja ) BCGADBCADGABHDEIACDFIJI $.
$}
pm2.01 $p |- ( ( ph -> -. ph ) -> -. ph ) $= ( wn id ja ) AABZEECZFD $.
${
pm2.01i.1 $e |- ( ph -> -. ph ) $.
pm2.01i $p |- -. ph $= ( wn wi pm2.01 ax-mp ) AACZDGBAEF $.
$}
${
pm2.01d.1 $e |- ( ph -> ( ps -> -. ps ) ) $.
pm2.01d $p |- ( ph -> -. ps ) $= ( wn id pm2.61d1 ) ABBDZCGEF $.
$}
pm2.6 $p |- ( ( -. ph -> ps ) -> ( ( ph -> ps ) -> ps ) ) $= ( wn wi id idd jad ) ACBDZABBHEHBFG $.
pm2.61 $p |- ( ( ph -> ps ) -> ( ( -. ph -> ps ) -> ps ) ) $= ( wn wi pm2.6 com12 ) ACBDABDBABEF $.
pm2.65 $p |- ( ( ph -> ps ) -> ( ( ph -> -. ps ) -> -. ph ) ) $= ( wi wn idd con3 jad ) ABCZABDADZHIEABFG $.
${
pm2.65i.1 $e |- ( ph -> ps ) $.
pm2.65i.2 $e |- ( ph -> -. ps ) $.
pm2.65i $p |- -. ph $= ( nsyl3 pm2.01i ) AABADCEF $.
pm2.65iOLD $p |- -. ph $= ( wn con2i con3i pm2.61i ) BAEABDFABCGH $.
$}
${
pm2.21dd.1 $e |- ( ph -> ps ) $.
pm2.21dd.2 $e |- ( ph -> -. ps ) $.
pm2.21dd $p |- ( ph -> ch ) $= ( pm2.65i pm2.21i ) ACABDEFG $.
$}
${
pm2.65d.1 $e |- ( ph -> ( ps -> ch ) ) $.
pm2.65d.2 $e |- ( ph -> ( ps -> -. ch ) ) $.
pm2.65d $p |- ( ph -> -. ps ) $= ( nsyld pm2.01d ) ABABCBEDFG $.
$}
${
mto.1 $e |- -. ps $.
mto.2 $e |- ( ph -> ps ) $.
mto $p |- -. ph $= ( wn a1i pm2.65i ) ABDBEACFG $.
$}
${
mtod.1 $e |- ( ph -> -. ch ) $.
mtod.2 $e |- ( ph -> ( ps -> ch ) ) $.
mtod $p |- ( ph -> -. ps ) $= ( wn a1d pm2.65d ) ABCEACFBDGH $.
$}
${
mtoi.1 $e |- -. ch $.
mtoi.2 $e |- ( ph -> ( ps -> ch ) ) $.
mtoi $p |- ( ph -> -. ps ) $= ( wn a1i mtod ) ABCCFADGEH $.
$}
${
mt2.1 $e |- ps $.
mt2.2 $e |- ( ph -> -. ps ) $.
mt2 $p |- -. ph $= ( a1i pm2.65i ) ABBACEDF $.
$}
${
mt3.1 $e |- -. ps $.
mt3.2 $e |- ( -. ph -> ps ) $.
mt3 $p |- ph $= ( wn mto notnotri ) AAEBCDFG $.
$}
peirce $p |- ( ( ( ph -> ps ) -> ph ) -> ph ) $= ( wi simplim id ja ) ABCAAABDAEF $.
looinv $p |- ( ( ( ph -> ps ) -> ps ) -> ( ( ps -> ph ) -> ph ) ) $= ( wi imim1 peirce syl6 ) ABCZBCBACGACAGBADABEF $.
bijust0 $p |- -. ( ( ph -> ph ) -> -. ( ph -> ph ) ) $= ( wi wn id pm2.01 mt2 ) AABZGCBGADGEF $.
bijust $p |- -. ( ( -. ( ( ph -> ps ) -> -. ( ps -> ph ) ) -> -. ( ( ph -> ps ) -> -. ( ps -> ph ) ) ) -> -. ( -. ( ( ph -> ps ) -> -. ( ps -> ph ) ) -> -. ( ( ph -> ps ) -> -. ( ps -> ph ) ) ) ) $= ( wi wn bijust0 ) ABCBACDCDE $.
$c <-> $.
wb $a wff ( ph <-> ps ) $.
df-bi $a |- -. ( ( ( ph <-> ps ) -> -. ( ( ph -> ps ) -> -. ( ps -> ph ) ) ) -> -. ( -. ( ( ph -> ps ) -> -. ( ps -> ph ) ) -> ( ph <-> ps ) ) ) $.
impbi $p |- ( ( ph -> ps ) -> ( ( ps -> ph ) -> ( ph <-> ps ) ) ) $= ( wi wb wn df-bi simprim ax-mp expi ) ABCZBACZABDZLJKECEZCZMLCZECEOABFNOGHI $.
${
impbii.1 $e |- ( ph -> ps ) $.
impbii.2 $e |- ( ps -> ph ) $.
impbii $p |- ( ph <-> ps ) $= ( wi wb impbi mp2 ) ABEBAEABFCDABGH $.
$}
${
impbidd.1 $e |- ( ph -> ( ps -> ( ch -> th ) ) ) $.
impbidd.2 $e |- ( ph -> ( ps -> ( th -> ch ) ) ) $.
impbidd $p |- ( ph -> ( ps -> ( ch <-> th ) ) ) $= ( wi wb impbi syl6c ) ABCDGDCGCDHEFCDIJ $.
$}
${
impbid21d.1 $e |- ( ps -> ( ch -> th ) ) $.
impbid21d.2 $e |- ( ph -> ( th -> ch ) ) $.
impbid21d $p |- ( ph -> ( ps -> ( ch <-> th ) ) ) $= ( wi wb impbi syl2imc ) BCDGADCGCDHEFCDIJ $.
$}
${
impbid.1 $e |- ( ph -> ( ps -> ch ) ) $.
impbid.2 $e |- ( ph -> ( ch -> ps ) ) $.
impbid $p |- ( ph -> ( ps <-> ch ) ) $= ( wb impbid21d pm2.43i ) ABCFAABCDEGH $.
$}
dfbi1 $p |- ( ( ph <-> ps ) <-> -. ( ( ph -> ps ) -> -. ( ps -> ph ) ) ) $= ( wb wi wn df-bi impbi con3rr3 mt3 ) ABCZABDBADEDEZCZJKDZKJDZEDABFMNLJKGHI $.
dfbi1ALT $p |- ( ( ph <-> ps ) <-> -. ( ( ph -> ps ) -> -. ( ps -> ph ) ) ) $= ( wch wth wb wi wn df-bi ax-1 ax-mp ax-3 ax-2 ) ABEZABFBAFGFGZFNMFGFGZMNEZA BHCDCFFZOPFZCDIRGZQGZFZQRFSPOFZSFZFZUASUBISUCTFZFZUDUAFUEUFTGZUCGZFZUEUHUIM NHUHUGIJTUCKJUESIJSUCTLJJRQKJJJ $.
biimp $p |- ( ( ph <-> ps ) -> ( ph -> ps ) ) $= ( wb wi wn df-bi simplim ax-mp syl ) ABCZABDZBADEZDEZKJMDZMJDEZDENABFNOGHKL GI $.
${
biimpi.1 $e |- ( ph <-> ps ) $.
biimpi $p |- ( ph -> ps ) $= ( wb wi biimp ax-mp ) ABDABECABFG $.
$}
${
sylbi.1 $e |- ( ph <-> ps ) $.
sylbi.2 $e |- ( ps -> ch ) $.
sylbi $p |- ( ph -> ch ) $= ( biimpi syl ) ABCABDFEG $.
$}
${
sylib.1 $e |- ( ph -> ps ) $.
sylib.2 $e |- ( ps <-> ch ) $.
sylib $p |- ( ph -> ch ) $= ( biimpi syl ) ABCDBCEFG $.
$}
${
sylbb.1 $e |- ( ph <-> ps ) $.
sylbb.2 $e |- ( ps <-> ch ) $.
sylbb $p |- ( ph -> ch ) $= ( biimpi sylbi ) ABCDBCEFG $.
$}
biimpr $p |- ( ( ph <-> ps ) -> ( ps -> ph ) ) $= ( wb wi wn dfbi1 simprim sylbi ) ABCABDZBADZEDEJABFIJGH $.
bicom1 $p |- ( ( ph <-> ps ) -> ( ps <-> ph ) ) $= ( wb biimpr biimp impbid ) ABCBAABDABEF $.
bicom $p |- ( ( ph <-> ps ) <-> ( ps <-> ph ) ) $= ( wb bicom1 impbii ) ABCBACABDBADE $.
${
bicomd.1 $e |- ( ph -> ( ps <-> ch ) ) $.
bicomd $p |- ( ph -> ( ch <-> ps ) ) $= ( wb bicom sylib ) ABCECBEDBCFG $.
$}
${
bicomi.1 $e |- ( ph <-> ps ) $.
bicomi $p |- ( ps <-> ph ) $= ( wb bicom1 ax-mp ) ABDBADCABEF $.
$}
${
impbid1.1 $e |- ( ph -> ( ps -> ch ) ) $.
impbid1.2 $e |- ( ch -> ps ) $.
impbid1 $p |- ( ph -> ( ps <-> ch ) ) $= ( wi a1i impbid ) ABCDCBFAEGH $.
$}
${
impbid2.1 $e |- ( ps -> ch ) $.
impbid2.2 $e |- ( ph -> ( ch -> ps ) ) $.
impbid2 $p |- ( ph -> ( ps <-> ch ) ) $= ( impbid1 bicomd ) ACBACBEDFG $.
$}
${
impcon4bid.1 $e |- ( ph -> ( ps -> ch ) ) $.
impcon4bid.2 $e |- ( ph -> ( -. ps -> -. ch ) ) $.
impcon4bid $p |- ( ph -> ( ps <-> ch ) ) $= ( con4d impbid ) ABCDABCEFG $.
$}
${
biimpri.1 $e |- ( ph <-> ps ) $.
biimpri $p |- ( ps -> ph ) $= ( bicomi biimpi ) BAABCDE $.
$}
${
biimpd.1 $e |- ( ph -> ( ps <-> ch ) ) $.
biimpd $p |- ( ph -> ( ps -> ch ) ) $= ( wb wi biimp syl ) ABCEBCFDBCGH $.
$}
${
mpbi.min $e |- ph $.
mpbi.maj $e |- ( ph <-> ps ) $.
mpbi $p |- ps $= ( biimpi ax-mp ) ABCABDEF $.
$}
${
mpbir.min $e |- ps $.
mpbir.maj $e |- ( ph <-> ps ) $.
mpbir $p |- ph $= ( biimpri ax-mp ) BACABDEF $.
$}
${
mpbid.min $e |- ( ph -> ps ) $.
mpbid.maj $e |- ( ph -> ( ps <-> ch ) ) $.
mpbid $p |- ( ph -> ch ) $= ( biimpd mpd ) ABCDABCEFG $.
$}
${
mpbii.min $e |- ps $.
mpbii.maj $e |- ( ph -> ( ps <-> ch ) ) $.
mpbii $p |- ( ph -> ch ) $= ( a1i mpbid ) ABCBADFEG $.
$}
${
sylibr.1 $e |- ( ph -> ps ) $.
sylibr.2 $e |- ( ch <-> ps ) $.
sylibr $p |- ( ph -> ch ) $= ( biimpri syl ) ABCDCBEFG $.
$}
${
sylbir.1 $e |- ( ps <-> ph ) $.
sylbir.2 $e |- ( ps -> ch ) $.
sylbir $p |- ( ph -> ch ) $= ( biimpri syl ) ABCBADFEG $.
$}
${
sylbbr.1 $e |- ( ph <-> ps ) $.
sylbbr.2 $e |- ( ps <-> ch ) $.
sylbbr $p |- ( ch -> ph ) $= ( biimpri sylibr ) CBABCEFDG $.
$}
${
sylbb1.1 $e |- ( ph <-> ps ) $.
sylbb1.2 $e |- ( ph <-> ch ) $.
sylbb1 $p |- ( ps -> ch ) $= ( biimpri sylib ) BACABDFEG $.
$}
${
sylbb2.1 $e |- ( ph <-> ps ) $.
sylbb2.2 $e |- ( ch <-> ps ) $.
sylbb2 $p |- ( ph -> ch ) $= ( biimpri sylbi ) ABCDCBEFG $.
$}
${
sylibd.1 $e |- ( ph -> ( ps -> ch ) ) $.
sylibd.2 $e |- ( ph -> ( ch <-> th ) ) $.
sylibd $p |- ( ph -> ( ps -> th ) ) $= ( biimpd syld ) ABCDEACDFGH $.
$}
${
sylbid.1 $e |- ( ph -> ( ps <-> ch ) ) $.
sylbid.2 $e |- ( ph -> ( ch -> th ) ) $.
sylbid $p |- ( ph -> ( ps -> th ) ) $= ( biimpd syld ) ABCDABCEGFH $.
$}
${
mpbidi.min $e |- ( th -> ( ph -> ps ) ) $.
mpbidi.maj $e |- ( ph -> ( ps <-> ch ) ) $.
mpbidi $p |- ( th -> ( ph -> ch ) ) $= ( biimpd sylcom ) DABCEABCFGH $.
$}
${
biimtrid.1 $e |- ( ph <-> ps ) $.
biimtrid.2 $e |- ( ch -> ( ps -> th ) ) $.
biimtrid $p |- ( ch -> ( ph -> th ) ) $= ( biimpi syl5 ) ABCDABEGFH $.
$}
${
biimtrrid.1 $e |- ( ps <-> ph ) $.
biimtrrid.2 $e |- ( ch -> ( ps -> th ) ) $.
biimtrrid $p |- ( ch -> ( ph -> th ) ) $= ( biimpri syl5 ) ABCDBAEGFH $.
$}
${
imbitrid.1 $e |- ( ph -> ps ) $.
imbitrid.2 $e |- ( ch -> ( ps <-> th ) ) $.
imbitrid $p |- ( ch -> ( ph -> th ) ) $= ( biimpd syl5 ) ABCDECBDFGH $.
syl5ibcom $p |- ( ph -> ( ch -> th ) ) $= ( imbitrid com12 ) CADABCDEFGH $.
$}
${
imbitrrid.1 $e |- ( ph -> th ) $.
imbitrrid.2 $e |- ( ch -> ( ps <-> th ) ) $.
imbitrrid $p |- ( ch -> ( ph -> ps ) ) $= ( bicomd imbitrid ) ADCBECBDFGH $.
syl5ibrcom $p |- ( ph -> ( ch -> ps ) ) $= ( imbitrrid com12 ) CABABCDEFGH $.
$}
${
biimprd.1 $e |- ( ph -> ( ps <-> ch ) ) $.
biimprd $p |- ( ph -> ( ch -> ps ) ) $= ( id imbitrrid ) CBACCEDF $.
$}
${
biimpcd.1 $e |- ( ph -> ( ps <-> ch ) ) $.
biimpcd $p |- ( ps -> ( ph -> ch ) ) $= ( id syl5ibcom ) BBACBEDF $.
biimprcd $p |- ( ch -> ( ph -> ps ) ) $= ( id syl5ibrcom ) CBACCEDF $.
$}
${
imbitrdi.1 $e |- ( ph -> ( ps -> ch ) ) $.
imbitrdi.2 $e |- ( ch <-> th ) $.
imbitrdi $p |- ( ph -> ( ps -> th ) ) $= ( biimpi syl6 ) ABCDECDFGH $.
$}
${
imbitrrdi.1 $e |- ( ph -> ( ps -> ch ) ) $.
imbitrrdi.2 $e |- ( th <-> ch ) $.
imbitrrdi $p |- ( ph -> ( ps -> th ) ) $= ( biimpri syl6 ) ABCDEDCFGH $.
$}
${
biimtrdi.1 $e |- ( ph -> ( ps <-> ch ) ) $.
biimtrdi.2 $e |- ( ch -> th ) $.
biimtrdi $p |- ( ph -> ( ps -> th ) ) $= ( biimpd syl6 ) ABCDABCEGFH $.
$}
${
biimtrrdi.1 $e |- ( ph -> ( ch <-> ps ) ) $.
biimtrrdi.2 $e |- ( ch -> th ) $.
biimtrrdi $p |- ( ph -> ( ps -> th ) ) $= ( biimprd syl6 ) ABCDACBEGFH $.
$}
${
syl7bi.1 $e |- ( ph <-> ps ) $.
syl7bi.2 $e |- ( ch -> ( th -> ( ps -> ta ) ) ) $.
syl7bi $p |- ( ch -> ( th -> ( ph -> ta ) ) ) $= ( biimpi syl7 ) ABCDEABFHGI $.
$}
${
syl8ib.1 $e |- ( ph -> ( ps -> ( ch -> th ) ) ) $.
syl8ib.2 $e |- ( th <-> ta ) $.
syl8ib $p |- ( ph -> ( ps -> ( ch -> ta ) ) ) $= ( biimpi syl8 ) ABCDEFDEGHI $.
$}
${
mpbird.min $e |- ( ph -> ch ) $.
mpbird.maj $e |- ( ph -> ( ps <-> ch ) ) $.
mpbird $p |- ( ph -> ps ) $= ( biimprd mpd ) ACBDABCEFG $.
$}
${
mpbiri.min $e |- ch $.
mpbiri.maj $e |- ( ph -> ( ps <-> ch ) ) $.
mpbiri $p |- ( ph -> ps ) $= ( a1i mpbird ) ABCCADFEG $.
$}
${
sylibrd.1 $e |- ( ph -> ( ps -> ch ) ) $.
sylibrd.2 $e |- ( ph -> ( th <-> ch ) ) $.
sylibrd $p |- ( ph -> ( ps -> th ) ) $= ( biimprd syld ) ABCDEADCFGH $.
$}
${
sylbird.1 $e |- ( ph -> ( ch <-> ps ) ) $.
sylbird.2 $e |- ( ph -> ( ch -> th ) ) $.
sylbird $p |- ( ph -> ( ps -> th ) ) $= ( biimprd syld ) ABCDACBEGFH $.
$}
biid $p |- ( ph <-> ph ) $= ( id impbii ) AAABZDC $.
biidd $p |- ( ph -> ( ps <-> ps ) ) $= ( wb biid a1i ) BBCABDE $.
pm5.1im $p |- ( ph -> ( ps -> ( ph <-> ps ) ) ) $= ( ax-1 impbid21d ) ABABBACABCD $.
${
2th.1 $e |- ph $.
2th.2 $e |- ps $.
2th $p |- ( ph <-> ps ) $= ( a1i impbii ) ABBADEABCEF $.
$}
${
2thd.1 $e |- ( ph -> ps ) $.
2thd.2 $e |- ( ph -> ch ) $.
2thd $p |- ( ph -> ( ps <-> ch ) ) $= ( wb pm5.1im sylc ) ABCBCFDEBCGH $.
$}
monothetic $p |- ( ( ph -> ph ) <-> ( ps -> ps ) ) $= ( wi id 2th ) AACBBCADBDE $.
${
ibi.1 $e |- ( ph -> ( ph <-> ps ) ) $.
ibi $p |- ( ph -> ps ) $= ( id mpbid ) AABADCE $.
$}
${
ibir.1 $e |- ( ph -> ( ps <-> ph ) ) $.
ibir $p |- ( ph -> ps ) $= ( bicomd ibi ) ABABACDE $.
$}
${
ibd.1 $e |- ( ph -> ( ps -> ( ps <-> ch ) ) ) $.
ibd $p |- ( ph -> ( ps -> ch ) ) $= ( wb biimp syli ) BABCECDBCFG $.
$}
pm5.74 $p |- ( ( ph -> ( ps <-> ch ) ) <-> ( ( ph -> ps ) <-> ( ph -> ch ) ) ) $= ( wb wi biimp imim3i biimpr impbid pm2.86d impbidd impbii ) ABCDZEZABEZACEZ DZNOPMBCABCFGMCBABCHGIQABCQABCOPFJQACBOPHJKL $.
${
pm5.74i.1 $e |- ( ph -> ( ps <-> ch ) ) $.
pm5.74i $p |- ( ( ph -> ps ) <-> ( ph -> ch ) ) $= ( wb wi pm5.74 mpbi ) ABCEFABFACFEDABCGH $.
$}
${
pm5.74ri.1 $e |- ( ( ph -> ps ) <-> ( ph -> ch ) ) $.
pm5.74ri $p |- ( ph -> ( ps <-> ch ) ) $= ( wb wi pm5.74 mpbir ) ABCEFABFACFEDABCGH $.
$}
${
pm5.74d.1 $e |- ( ph -> ( ps -> ( ch <-> th ) ) ) $.
pm5.74d $p |- ( ph -> ( ( ps -> ch ) <-> ( ps -> th ) ) ) $= ( wb wi pm5.74 sylib ) ABCDFGBCGBDGFEBCDHI $.
$}
${
pm5.74rd.1 $e |- ( ph -> ( ( ps -> ch ) <-> ( ps -> th ) ) ) $.
pm5.74rd $p |- ( ph -> ( ps -> ( ch <-> th ) ) ) $= ( wi wb pm5.74 sylibr ) ABCFBDFGBCDGFEBCDHI $.
$}
${
bitri.1 $e |- ( ph <-> ps ) $.
bitri.2 $e |- ( ps <-> ch ) $.
bitri $p |- ( ph <-> ch ) $= ( sylbb sylbbr impbii ) ACABCDEFABCDEGH $.
$}
${
bitr2i.1 $e |- ( ph <-> ps ) $.
bitr2i.2 $e |- ( ps <-> ch ) $.
bitr2i $p |- ( ch <-> ph ) $= ( bitri bicomi ) ACABCDEFG $.
$}
${
bitr3i.1 $e |- ( ps <-> ph ) $.
bitr3i.2 $e |- ( ps <-> ch ) $.
bitr3i $p |- ( ph <-> ch ) $= ( bicomi bitri ) ABCBADFEG $.
$}
${
bitr4i.1 $e |- ( ph <-> ps ) $.
bitr4i.2 $e |- ( ch <-> ps ) $.
bitr4i $p |- ( ph <-> ch ) $= ( bicomi bitri ) ABCDCBEFG $.
$}
${
bitrd.1 $e |- ( ph -> ( ps <-> ch ) ) $.
bitrd.2 $e |- ( ph -> ( ch <-> th ) ) $.
bitrd $p |- ( ph -> ( ps <-> th ) ) $= ( wi pm5.74i bitri pm5.74ri ) ABDABGACGADGABCEHACDFHIJ $.
$}
${
bitr2d.1 $e |- ( ph -> ( ps <-> ch ) ) $.
bitr2d.2 $e |- ( ph -> ( ch <-> th ) ) $.
bitr2d $p |- ( ph -> ( th <-> ps ) ) $= ( bitrd bicomd ) ABDABCDEFGH $.
$}
${
bitr3d.1 $e |- ( ph -> ( ps <-> ch ) ) $.
bitr3d.2 $e |- ( ph -> ( ps <-> th ) ) $.
bitr3d $p |- ( ph -> ( ch <-> th ) ) $= ( bicomd bitrd ) ACBDABCEGFH $.
$}
${
bitr4d.1 $e |- ( ph -> ( ps <-> ch ) ) $.
bitr4d.2 $e |- ( ph -> ( th <-> ch ) ) $.
bitr4d $p |- ( ph -> ( ps <-> th ) ) $= ( bicomd bitrd ) ABCDEADCFGH $.
$}
${
bitrid.1 $e |- ( ph <-> ps ) $.
bitrid.2 $e |- ( ch -> ( ps <-> th ) ) $.
bitrid $p |- ( ch -> ( ph <-> th ) ) $= ( wb a1i bitrd ) CABDABGCEHFI $.
$}
${
bitr2id.1 $e |- ( ph <-> ps ) $.
bitr2id.2 $e |- ( ch -> ( ps <-> th ) ) $.
bitr2id $p |- ( ch -> ( th <-> ph ) ) $= ( bitrid bicomd ) CADABCDEFGH $.
$}
${
bitr3id.1 $e |- ( ps <-> ph ) $.
bitr3id.2 $e |- ( ch -> ( ps <-> th ) ) $.
bitr3id $p |- ( ch -> ( ph <-> th ) ) $= ( bicomi bitrid ) ABCDBAEGFH $.
$}
${
bitr3di.1 $e |- ( ph -> ( ps <-> ch ) ) $.
bitr3di.2 $e |- ( ps <-> th ) $.
bitr3di $p |- ( ph -> ( ch <-> th ) ) $= ( bicomi bitr2id ) DBACBDFGEH $.
$}
${
bitrdi.1 $e |- ( ph -> ( ps <-> ch ) ) $.
bitrdi.2 $e |- ( ch <-> th ) $.
bitrdi $p |- ( ph -> ( ps <-> th ) ) $= ( wb a1i bitrd ) ABCDECDGAFHI $.
$}
${
bitr2di.1 $e |- ( ph -> ( ps <-> ch ) ) $.
bitr2di.2 $e |- ( ch <-> th ) $.
bitr2di $p |- ( ph -> ( th <-> ps ) ) $= ( bitrdi bicomd ) ABDABCDEFGH $.
$}
${
bitr4di.1 $e |- ( ph -> ( ps <-> ch ) ) $.
bitr4di.2 $e |- ( th <-> ch ) $.
bitr4di $p |- ( ph -> ( ps <-> th ) ) $= ( bicomi bitrdi ) ABCDEDCFGH $.
$}
${
bitr4id.2 $e |- ( ps <-> ch ) $.
bitr4id.1 $e |- ( ph -> ( th <-> ch ) ) $.
bitr4id $p |- ( ph -> ( ps <-> th ) ) $= ( bicomi bitr2di ) ADCBFBCEGH $.
$}
${
3imtr3.1 $e |- ( ph -> ps ) $.
3imtr3.2 $e |- ( ph <-> ch ) $.
3imtr3.3 $e |- ( ps <-> th ) $.
3imtr3i $p |- ( ch -> th ) $= ( sylbir sylib ) CBDCABFEHGI $.
$}
${
3imtr4.1 $e |- ( ph -> ps ) $.
3imtr4.2 $e |- ( ch <-> ph ) $.
3imtr4.3 $e |- ( th <-> ps ) $.
3imtr4i $p |- ( ch -> th ) $= ( sylbi sylibr ) CBDCABFEHGI $.
$}
${
3imtr3d.1 $e |- ( ph -> ( ps -> ch ) ) $.
3imtr3d.2 $e |- ( ph -> ( ps <-> th ) ) $.
3imtr3d.3 $e |- ( ph -> ( ch <-> ta ) ) $.
3imtr3d $p |- ( ph -> ( th -> ta ) ) $= ( sylibd sylbird ) ADBEGABCEFHIJ $.
$}
${
3imtr4d.1 $e |- ( ph -> ( ps -> ch ) ) $.
3imtr4d.2 $e |- ( ph -> ( th <-> ps ) ) $.
3imtr4d.3 $e |- ( ph -> ( ta <-> ch ) ) $.
3imtr4d $p |- ( ph -> ( th -> ta ) ) $= ( sylibrd sylbid ) ADBEGABCEFHIJ $.
$}
${
3imtr3g.1 $e |- ( ph -> ( ps -> ch ) ) $.
3imtr3g.2 $e |- ( ps <-> th ) $.
3imtr3g.3 $e |- ( ch <-> ta ) $.
3imtr3g $p |- ( ph -> ( th -> ta ) ) $= ( biimtrrid imbitrdi ) ADCEDBACGFIHJ $.
$}
${
3imtr4g.1 $e |- ( ph -> ( ps -> ch ) ) $.
3imtr4g.2 $e |- ( th <-> ps ) $.
3imtr4g.3 $e |- ( ta <-> ch ) $.
3imtr4g $p |- ( ph -> ( th -> ta ) ) $= ( biimtrid imbitrrdi ) ADCEDBACGFIHJ $.
$}
${
3bitri.1 $e |- ( ph <-> ps ) $.
3bitri.2 $e |- ( ps <-> ch ) $.
3bitri.3 $e |- ( ch <-> th ) $.
3bitri $p |- ( ph <-> th ) $= ( bitri ) ABDEBCDFGHH $.
3bitrri $p |- ( th <-> ph ) $= ( bitr2i bitr3i ) DCAGABCEFHI $.
$}
${
3bitr2i.1 $e |- ( ph <-> ps ) $.
3bitr2i.2 $e |- ( ch <-> ps ) $.
3bitr2i.3 $e |- ( ch <-> th ) $.
3bitr2i $p |- ( ph <-> th ) $= ( bitr4i bitri ) ACDABCEFHGI $.
3bitr2ri $p |- ( th <-> ph ) $= ( bitr4i bitr2i ) ACDABCEFHGI $.
$}
${
3bitr3i.1 $e |- ( ph <-> ps ) $.
3bitr3i.2 $e |- ( ph <-> ch ) $.
3bitr3i.3 $e |- ( ps <-> th ) $.
3bitr3i $p |- ( ch <-> th ) $= ( bitr3i bitri ) CBDCABFEHGI $.
3bitr3ri $p |- ( th <-> ch ) $= ( bitr3i ) DBCGBACEFHH $.
$}
${
3bitr4i.1 $e |- ( ph <-> ps ) $.
3bitr4i.2 $e |- ( ch <-> ph ) $.
3bitr4i.3 $e |- ( th <-> ps ) $.
3bitr4i $p |- ( ch <-> th ) $= ( bitr4i bitri ) CADFABDEGHI $.
3bitr4ri $p |- ( th <-> ch ) $= ( bitr4i bitr2i ) CADFABDEGHI $.
$}
${
3bitrd.1 $e |- ( ph -> ( ps <-> ch ) ) $.
3bitrd.2 $e |- ( ph -> ( ch <-> th ) ) $.
3bitrd.3 $e |- ( ph -> ( th <-> ta ) ) $.
3bitrd $p |- ( ph -> ( ps <-> ta ) ) $= ( bitrd ) ABDEABCDFGIHI $.
3bitrrd $p |- ( ph -> ( ta <-> ps ) ) $= ( bitr2d bitr3d ) ADEBHABCDFGIJ $.
$}
${
3bitr2d.1 $e |- ( ph -> ( ps <-> ch ) ) $.
3bitr2d.2 $e |- ( ph -> ( th <-> ch ) ) $.
3bitr2d.3 $e |- ( ph -> ( th <-> ta ) ) $.
3bitr2d $p |- ( ph -> ( ps <-> ta ) ) $= ( bitr4d bitrd ) ABDEABCDFGIHJ $.
3bitr2rd $p |- ( ph -> ( ta <-> ps ) ) $= ( bitr4d bitr2d ) ABDEABCDFGIHJ $.
$}
${
3bitr3d.1 $e |- ( ph -> ( ps <-> ch ) ) $.
3bitr3d.2 $e |- ( ph -> ( ps <-> th ) ) $.
3bitr3d.3 $e |- ( ph -> ( ch <-> ta ) ) $.
3bitr3d $p |- ( ph -> ( th <-> ta ) ) $= ( bitr3d bitrd ) ADCEABDCGFIHJ $.
3bitr3rd $p |- ( ph -> ( ta <-> th ) ) $= ( bitr3d ) ACEDHABCDFGII $.
$}
${
3bitr4d.1 $e |- ( ph -> ( ps <-> ch ) ) $.
3bitr4d.2 $e |- ( ph -> ( th <-> ps ) ) $.
3bitr4d.3 $e |- ( ph -> ( ta <-> ch ) ) $.
3bitr4d $p |- ( ph -> ( th <-> ta ) ) $= ( bitr4d bitrd ) ADBEGABCEFHIJ $.
3bitr4rd $p |- ( ph -> ( ta <-> th ) ) $= ( bitr4d ) AEBDAECBHFIGI $.
$}
${
3bitr3g.1 $e |- ( ph -> ( ps <-> ch ) ) $.
3bitr3g.2 $e |- ( ps <-> th ) $.
3bitr3g.3 $e |- ( ch <-> ta ) $.
3bitr3g $p |- ( ph -> ( th <-> ta ) ) $= ( bitr3id bitrdi ) ADCEDBACGFIHJ $.
$}
${
3bitr4g.1 $e |- ( ph -> ( ps <-> ch ) ) $.
3bitr4g.2 $e |- ( th <-> ps ) $.
3bitr4g.3 $e |- ( ta <-> ch ) $.
3bitr4g $p |- ( ph -> ( th <-> ta ) ) $= ( bitrid bitr4di ) ADCEDBACGFIHJ $.
$}
notnotb $p |- ( ph <-> -. -. ph ) $= ( wn notnot notnotr impbii ) AABBACADE $.
con34b $p |- ( ( ph -> ps ) <-> ( -. ps -> -. ph ) ) $= ( wi wn con3 con4 impbii ) ABCBDADCABEBAFG $.
${
con4bid.1 $e |- ( ph -> ( -. ps <-> -. ch ) ) $.
con4bid $p |- ( ph -> ( ps <-> ch ) ) $= ( wn biimprd con4d biimpd impcon4bid ) ABCACBABEZCEZDFGAJKDHI $.
$}
${
notbid.1 $e |- ( ph -> ( ps <-> ch ) ) $.
notbid $p |- ( ph -> ( -. ps <-> -. ch ) ) $= ( wn notnotb 3bitr3g con4bid ) ABEZCEZABCIEJEDBFCFGH $.
$}
notbi $p |- ( ( ph <-> ps ) <-> ( -. ph <-> -. ps ) ) $= ( wb wn id notbid con4bid impbii ) ABCZADBDCZIABIEFJABJEGH $.
${
notbii.1 $e |- ( ph <-> ps ) $.
notbii $p |- ( -. ph <-> -. ps ) $= ( wb wn notbi mpbi ) ABDAEBEDCABFG $.
$}
${
con4bii.1 $e |- ( -. ph <-> -. ps ) $.
con4bii $p |- ( ph <-> ps ) $= ( wb wn notbi mpbir ) ABDAEBEDCABFG $.
$}
${
mtbi.1 $e |- -. ph $.
mtbi.2 $e |- ( ph <-> ps ) $.
mtbi $p |- -. ps $= ( biimpri mto ) BACABDEF $.
$}
${
mtbir.1 $e |- -. ps $.
mtbir.2 $e |- ( ph <-> ps ) $.
mtbir $p |- -. ph $= ( bicomi mtbi ) BACABDEF $.
$}
${
mtbid.min $e |- ( ph -> -. ps ) $.
mtbid.maj $e |- ( ph -> ( ps <-> ch ) ) $.
mtbid $p |- ( ph -> -. ch ) $= ( biimprd mtod ) ACBDABCEFG $.
$}
${
mtbird.min $e |- ( ph -> -. ch ) $.
mtbird.maj $e |- ( ph -> ( ps <-> ch ) ) $.
mtbird $p |- ( ph -> -. ps ) $= ( biimpd mtod ) ABCDABCEFG $.
$}
${
mtbii.min $e |- -. ps $.
mtbii.maj $e |- ( ph -> ( ps <-> ch ) ) $.
mtbii $p |- ( ph -> -. ch ) $= ( biimprd mtoi ) ACBDABCEFG $.
$}
${
mtbiri.min $e |- -. ch $.
mtbiri.maj $e |- ( ph -> ( ps <-> ch ) ) $.
mtbiri $p |- ( ph -> -. ps ) $= ( biimpd mtoi ) ABCDABCEFG $.
$}
${
sylnib.1 $e |- ( ph -> -. ps ) $.
sylnib.2 $e |- ( ps <-> ch ) $.
sylnib $p |- ( ph -> -. ch ) $= ( biimpri nsyl ) ABCDBCEFG $.
$}
${
sylnibr.1 $e |- ( ph -> -. ps ) $.
sylnibr.2 $e |- ( ch <-> ps ) $.
sylnibr $p |- ( ph -> -. ch ) $= ( bicomi sylnib ) ABCDCBEFG $.
$}
${
sylnbi.1 $e |- ( ph <-> ps ) $.
sylnbi.2 $e |- ( -. ps -> ch ) $.
sylnbi $p |- ( -. ph -> ch ) $= ( wn notbii sylbi ) AFBFCABDGEH $.
$}
${
sylnbir.1 $e |- ( ps <-> ph ) $.
sylnbir.2 $e |- ( -. ps -> ch ) $.
sylnbir $p |- ( -. ph -> ch ) $= ( bicomi sylnbi ) ABCBADFEG $.
$}
${
xchnxbi.1 $e |- ( -. ph <-> ps ) $.
xchnxbi.2 $e |- ( ph <-> ch ) $.
xchnxbi $p |- ( -. ch <-> ps ) $= ( wn notbii bitr3i ) CFAFBACEGDH $.
$}
${
xchnxbir.1 $e |- ( -. ph <-> ps ) $.
xchnxbir.2 $e |- ( ch <-> ph ) $.
xchnxbir $p |- ( -. ch <-> ps ) $= ( bicomi xchnxbi ) ABCDCAEFG $.
$}
${
xchbinx.1 $e |- ( ph <-> -. ps ) $.
xchbinx.2 $e |- ( ps <-> ch ) $.
xchbinx $p |- ( ph <-> -. ch ) $= ( wn notbii bitri ) ABFCFDBCEGH $.
$}
${
xchbinxr.1 $e |- ( ph <-> -. ps ) $.
xchbinxr.2 $e |- ( ch <-> ps ) $.
xchbinxr $p |- ( ph <-> -. ch ) $= ( bicomi xchbinx ) ABCDCBEFG $.
$}
${
imbi2i.1 $e |- ( ph <-> ps ) $.
imbi2i $p |- ( ( ch -> ph ) <-> ( ch -> ps ) ) $= ( wb a1i pm5.74i ) CABABECDFG $.
$}
${
bibi2i.1 $e |- ( ph <-> ps ) $.
bibi2i $p |- ( ( ch <-> ph ) <-> ( ch <-> ps ) ) $= ( wb id bitrdi bitr4di impbii ) CAEZCBEZJCABJFDGKCBAKFDHI $.
bibi1i $p |- ( ( ph <-> ch ) <-> ( ps <-> ch ) ) $= ( wb bicom bibi2i 3bitri ) ACECAECBEBCEACFABCDGCBFH $.
${
bibi12i.2 $e |- ( ch <-> th ) $.
bibi12i $p |- ( ( ph <-> ch ) <-> ( ps <-> th ) ) $= ( wb bibi2i bibi1i bitri ) ACGADGBDGCDAFHABDEIJ $.
$}
$}
${
imbid.1 $e |- ( ph -> ( ps <-> ch ) ) $.
imbi2d $p |- ( ph -> ( ( th -> ps ) <-> ( th -> ch ) ) ) $= ( wb a1d pm5.74d ) ADBCABCFDEGH $.
imbi1d $p |- ( ph -> ( ( ps -> th ) <-> ( ch -> th ) ) ) $= ( wi biimprd imim1d biimpd impbid ) ABDFCDFACBDABCEGHABCDABCEIHJ $.
bibi2d $p |- ( ph -> ( ( th <-> ps ) <-> ( th <-> ch ) ) ) $= ( wb wi pm5.74i bibi2i pm5.74 3bitr4i pm5.74ri ) ADBFZDCFZADGZABGZFOACGZF AMGANGPQOABCEHIADBJADCJKL $.
bibi1d $p |- ( ph -> ( ( ps <-> th ) <-> ( ch <-> th ) ) ) $= ( wb bibi2d bicom 3bitr4g ) ADBFDCFBDFCDFABCDEGBDHCDHI $.
$}
${
imbi12d.1 $e |- ( ph -> ( ps <-> ch ) ) $.
imbi12d.2 $e |- ( ph -> ( th <-> ta ) ) $.
imbi12d $p |- ( ph -> ( ( ps -> th ) <-> ( ch -> ta ) ) ) $= ( wi imbi1d imbi2d bitrd ) ABDHCDHCEHABCDFIADECGJK $.
bibi12d $p |- ( ph -> ( ( ps <-> th ) <-> ( ch <-> ta ) ) ) $= ( wb bibi1d bibi2d bitrd ) ABDHCDHCEHABCDFIADECGJK $.
$}
imbi12 $p |- ( ( ph <-> ps ) -> ( ( ch <-> th ) -> ( ( ph -> ch ) <-> ( ps -> th ) ) ) ) $= ( wb wi wn simplim simprim imbi12d expi ) ABEZCDEZACFBDFELMGZFGABCDLNHLMIJK $.
imbi1 $p |- ( ( ph <-> ps ) -> ( ( ph -> ch ) <-> ( ps -> ch ) ) ) $= ( wb id imbi1d ) ABDZABCGEF $.
imbi2 $p |- ( ( ph <-> ps ) -> ( ( ch -> ph ) <-> ( ch -> ps ) ) ) $= ( wb id imbi2d ) ABDZABCGEF $.
${
imbi1i.1 $e |- ( ph <-> ps ) $.
imbi1i $p |- ( ( ph -> ch ) <-> ( ps -> ch ) ) $= ( wb wi imbi1 ax-mp ) ABEACFBCFEDABCGH $.
$}
${
imbi12i.1 $e |- ( ph <-> ps ) $.
imbi12i.2 $e |- ( ch <-> th ) $.
imbi12i $p |- ( ( ph -> ch ) <-> ( ps -> th ) ) $= ( wb wi imbi12 mp2 ) ABGCDGACHBDHGEFABCDIJ $.
$}
bibi1 $p |- ( ( ph <-> ps ) -> ( ( ph <-> ch ) <-> ( ps <-> ch ) ) ) $= ( wb id bibi1d ) ABDZABCGEF $.
bitr3 $p |- ( ( ph <-> ps ) -> ( ( ph <-> ch ) -> ( ps <-> ch ) ) ) $= ( wb bibi1 biimpd ) ABDACDBCDABCEF $.
con2bi $p |- ( ( ph <-> -. ps ) <-> ( ps <-> -. ph ) ) $= ( wn wb notbi notnotb bibi2i bicom 3bitr2i ) ABCZDACZJCZDKBDBKDAJEBLKBFGKBH I $.
${
con2bid.1 $e |- ( ph -> ( ps <-> -. ch ) ) $.
con2bid $p |- ( ph -> ( ch <-> -. ps ) ) $= ( wn wb con2bi sylibr ) ABCEFCBEFDCBGH $.
$}
${
con1bid.1 $e |- ( ph -> ( -. ps <-> ch ) ) $.
con1bid $p |- ( ph -> ( -. ch <-> ps ) ) $= ( wn bicomd con2bid ) ABCEACBABECDFGF $.
$}
${
con1bii.1 $e |- ( -. ph <-> ps ) $.
con1bii $p |- ( -. ps <-> ph ) $= ( wn notnotb xchbinx bicomi ) ABDAADBAECFG $.
$}
${
con2bii.1 $e |- ( ph <-> -. ps ) $.
con2bii $p |- ( ps <-> -. ph ) $= ( wn notnotb xchbinxr ) BBDABECF $.
$}
con1b $p |- ( ( -. ph -> ps ) <-> ( -. ps -> ph ) ) $= ( wn wi con1 impbii ) ACBDBCADABEBAEF $.
con2b $p |- ( ( ph -> -. ps ) <-> ( ps -> -. ph ) ) $= ( wn wi con2 impbii ) ABCDBACDABEBAEF $.
biimt $p |- ( ph -> ( ps <-> ( ph -> ps ) ) ) $= ( wi ax-1 pm2.27 impbid2 ) ABABCBADABEF $.
pm5.5 $p |- ( ph -> ( ( ph -> ps ) <-> ps ) ) $= ( wi biimt bicomd ) ABABCABDE $.
${
a1bi.1 $e |- ph $.
a1bi $p |- ( ps <-> ( ph -> ps ) ) $= ( wi wb biimt ax-mp ) ABABDECABFG $.
$}
${
mt2bi.1 $e |- ph $.
mt2bi $p |- ( -. ps <-> ( ps -> -. ph ) ) $= ( wn wi a1bi con2b bitri ) BDZAIEBADEAICFABGH $.
$}
mtt $p |- ( -. ph -> ( -. ps <-> ( ps -> ph ) ) ) $= ( wn wi biimt con34b bitr4di ) ACZBCZHIDBADHIEBAFG $.
imnot $p |- ( -. ps -> ( ( ph -> ps ) <-> -. ph ) ) $= ( wn wi mtt bicomd ) BCACABDBAEF $.
pm5.501 $p |- ( ph -> ( ps <-> ( ph <-> ps ) ) ) $= ( wb pm5.1im biimp com12 impbid ) ABABCZABDHABABEFG $.
ibib $p |- ( ( ph -> ps ) <-> ( ph -> ( ph <-> ps ) ) ) $= ( wb pm5.501 pm5.74i ) ABABCABDE $.
ibibr $p |- ( ( ph -> ps ) <-> ( ph -> ( ps <-> ph ) ) ) $= ( wb pm5.501 bicom bitrdi pm5.74i ) ABBACZABABCHABDABEFG $.
${
tbt.1 $e |- ph $.
tbt $p |- ( ps <-> ( ps <-> ph ) ) $= ( wb ibibr pm5.74ri ax-mp ) ABBADZDCABHABEFG $.
$}
nbn2 $p |- ( -. ph -> ( -. ps <-> ( ph <-> ps ) ) ) $= ( wn wb pm5.501 notbi bitr4di ) ACZBCZHIDABDHIEABFG $.
bibif $p |- ( -. ps -> ( ( ph <-> ps ) <-> -. ph ) ) $= ( wn wb nbn2 bicom bitr2di ) BCACBADABDBAEBAFG $.
${
nbn.1 $e |- -. ph $.
nbn $p |- ( -. ps <-> ( ps <-> ph ) ) $= ( wb wn bibif ax-mp bicomi ) BADZBEZAEIJDCBAFGH $.
$}
${
nbn3.1 $e |- ph $.
nbn3 $p |- ( -. ps <-> ( ps <-> -. ph ) ) $= ( wn notnoti nbn ) ADBACEF $.
$}
pm5.21im $p |- ( -. ph -> ( -. ps -> ( ph <-> ps ) ) ) $= ( wn wb nbn2 biimpd ) ACBCABDABEF $.
${
2false.1 $e |- -. ph $.
2false.2 $e |- -. ps $.
2false $p |- ( ph <-> ps ) $= ( wn 2th con4bii ) ABAEBECDFG $.
$}
${
2falsed.1 $e |- ( ph -> -. ps ) $.
2falsed.2 $e |- ( ph -> -. ch ) $.
2falsed $p |- ( ph -> ( ps <-> ch ) ) $= ( wn 2thd con4bid ) ABCABFCFDEGH $.
$}
${
pm5.21ni.1 $e |- ( ph -> ps ) $.
pm5.21ni.2 $e |- ( ch -> ps ) $.
pm5.21ni $p |- ( -. ps -> ( ph <-> ch ) ) $= ( wn con3i 2falsed ) BFACABDGCBEGH $.
${
pm5.21nii.3 $e |- ( ps -> ( ph <-> ch ) ) $.
pm5.21nii $p |- ( ph <-> ch ) $= ( wb pm5.21ni pm2.61i ) BACGFABCDEHI $.
$}
$}
${
pm5.21ndd.1 $e |- ( ph -> ( ch -> ps ) ) $.
pm5.21ndd.2 $e |- ( ph -> ( th -> ps ) ) $.
pm5.21ndd.3 $e |- ( ph -> ( ps -> ( ch <-> th ) ) ) $.
pm5.21ndd $p |- ( ph -> ( ch <-> th ) ) $= ( wb wn con3d pm5.21im syl6c pm2.61d ) ABCDHZGABICIDINACBEJADBFJCDKLM $.
$}
${
bija.1 $e |- ( ph -> ( ps -> ch ) ) $.
bija.2 $e |- ( -. ph -> ( -. ps -> ch ) ) $.
bija $p |- ( ( ph <-> ps ) -> ch ) $= ( wb biimpr syli wn biimp con3d pm2.61d ) ABFZBCBMACABGDHBIMAICMABABJKEHL $.
$}
pm5.18 $p |- ( ( ph <-> ps ) <-> -. ( ph <-> -. ps ) ) $= ( wb wn pm5.501 con1bid bitr2d nbn2 pm2.61i ) AABCZABDZCZDZCAMBJABLAKEFABEG ADZMKJNKLAKHFABHGI $.
xor3 $p |- ( -. ( ph <-> ps ) <-> ( ph <-> -. ps ) ) $= ( wn wb pm5.18 con2bii bicomi ) ABCDZABDZCIHABEFG $.
nbbn $p |- ( ( -. ph <-> ps ) <-> -. ( ph <-> ps ) ) $= ( wn wb pm5.18 notbi xchbinxr ) ACBDACBCDABDACBEABFG $.
nbbnOLD $p |- ( ( -. ph <-> ps ) <-> -. ( ph <-> ps ) ) $= ( wb wn xor3 con2bi bicom 3bitrri ) ABCDABDCBADZCIBCABEABFBIGH $.
biass $p |- ( ( ( ph <-> ps ) <-> ch ) <-> ( ph <-> ( ps <-> ch ) ) ) $= ( wb pm5.501 bibi1d bitr3d wn nbbn nbn2 bitr3id pm2.61i ) AABDZCDZABCDZDZDA ONPABMCABEFAOEGAHZOHZNPRBHZCDQNBCIQSMCABJFKAOJGL $.
birot $p |- ( ( ph <-> ( ps <-> ch ) ) <-> ( ps <-> ( ch <-> ph ) ) ) $= ( wb bicom biass bitri ) ABCDZDHADBCADDAHEBCAFG $.
biluk $p |- ( ( ph <-> ps ) <-> ( ( ch <-> ps ) <-> ( ph <-> ch ) ) ) $= ( wb bicom bibi1i biass bitri mpbi bitr4i ) ABDZCBACDZDZDZCBDLDKCDZMDKNDOBA DZCDMKPCABEFBACGHKCMGICBLGJ $.
pm5.19 $p |- -. ( ph <-> -. ph ) $= ( wb wn biid pm5.18 mpbi ) AABAACBCADAAEF $.
bi2.04 $p |- ( ( ph -> ( ps -> ch ) ) <-> ( ps -> ( ph -> ch ) ) ) $= ( wi pm2.04 impbii ) ABCDDBACDDABCEBACEF $.
pm5.4 $p |- ( ( ph -> ( ph -> ps ) ) <-> ( ph -> ps ) ) $= ( wi pm5.5 pm5.74i ) AABCBABDE $.
imdi $p |- ( ( ph -> ( ps -> ch ) ) <-> ( ( ph -> ps ) -> ( ph -> ch ) ) ) $= ( wi ax-2 pm2.86 impbii ) ABCDDABDACDDABCEABCFG $.
pm5.41 $p |- ( ( ( ph -> ps ) -> ( ph -> ch ) ) <-> ( ph -> ( ps -> ch ) ) ) $= ( wi imdi bicomi ) ABCDDABDACDDABCEF $.
imbibi $p |- ( ( ( ph -> ps ) <-> ch ) -> ( ph -> ( ps <-> ch ) ) ) $= ( wi wb bitr3 pm5.5 syl11 ) ABDZBEICEBCEAIBCFABGH $.
imbibiOLD $p |- ( ( ( ph -> ps ) <-> ch ) -> ( ph -> ( ps <-> ch ) ) ) $= ( wi wb pm5.4 imbi2 bitr3id pm5.74rd ) ABDZCEZABCJAJDKACDABFJCAGHI $.
pm4.8 $p |- ( ( ph -> -. ph ) <-> -. ph ) $= ( wn wi pm2.01 ax-1 impbii ) AABZCGADGAEF $.
pm4.81 $p |- ( ( -. ph -> ph ) <-> ph ) $= ( wn wi pm2.18 pm2.24 impbii ) ABACAADAAEF $.
imim21b $p |- ( ( ps -> ph ) -> ( ( ( ph -> ch ) -> ( ps -> th ) ) <-> ( ps -> ( ch -> th ) ) ) ) $= ( wi bi2.04 wb pm5.5 imbi1d imim2i pm5.74d bitrid ) ACEZBDEEBMDEZEBAEZBCDEZ EMBDFOBNPANPGBAMCDACHIJKL $.
$c /\ $.
wa $a wff ( ph /\ ps ) $.
df-an $a |- ( ( ph /\ ps ) <-> -. ( ph -> -. ps ) ) $.
pm4.63 $p |- ( -. ( ph -> -. ps ) <-> ( ph /\ ps ) ) $= ( wa wn wi df-an bicomi ) ABCABDEDABFG $.
pm4.67 $p |- ( -. ( -. ph -> -. ps ) <-> ( -. ph /\ ps ) ) $= ( wn pm4.63 ) ACBD $.
imnan $p |- ( ( ph -> -. ps ) <-> -. ( ph /\ ps ) ) $= ( wa wn wi df-an con2bii ) ABCABDEABFG $.
${
imnani.1 $e |- -. ( ph /\ ps ) $.
imnani $p |- ( ph -> -. ps ) $= ( wn wi wa imnan mpbir ) ABDEABFDCABGH $.
$}
iman $p |- ( ( ph -> ps ) <-> -. ( ph /\ -. ps ) ) $= ( wi wn wa notnotb imbi2i imnan bitri ) ABCABDZDZCAJEDBKABFGAJHI $.
pm3.24 $p |- -. ( ph /\ -. ph ) $= ( wi wn wa id iman mpbi ) AABAACDCAEAAFG $.
annim $p |- ( ( ph /\ -. ps ) <-> -. ( ph -> ps ) ) $= ( wi wn wa iman con2bii ) ABCABDEABFG $.
pm4.61 $p |- ( -. ( ph -> ps ) <-> ( ph /\ -. ps ) ) $= ( wn wa wi annim bicomi ) ABCDABECABFG $.
pm4.65 $p |- ( -. ( -. ph -> ps ) <-> ( -. ph /\ -. ps ) ) $= ( wn pm4.61 ) ACBD $.
${
imp.1 $e |- ( ph -> ( ps -> ch ) ) $.
imp $p |- ( ( ph /\ ps ) -> ch ) $= ( wa wn wi df-an impi sylbi ) ABEABFGFCABHABCDIJ $.
impcom $p |- ( ( ps /\ ph ) -> ch ) $= ( com12 imp ) BACABCDEF $.
$}
${
con3dimp.1 $e |- ( ph -> ( ps -> ch ) ) $.
con3dimp $p |- ( ( ph /\ -. ch ) -> -. ps ) $= ( wn con3d imp ) ACEBEABCDFG $.
$}
${
mpnanrd.1 $e |- ( ph -> ps ) $.
mpnanrd.2 $e |- ( ph -> -. ( ps /\ ch ) ) $.
mpnanrd $p |- ( ph -> -. ch ) $= ( wn wa wi imnan sylibr mpd ) ABCFZDABCGFBLHEBCIJK $.
$}
${
impd.1 $e |- ( ph -> ( ps -> ( ch -> th ) ) ) $.
impd $p |- ( ph -> ( ( ps /\ ch ) -> th ) ) $= ( wa wi com3l imp com12 ) BCFADBCADGABCDEHIJ $.
impcomd $p |- ( ph -> ( ( ch /\ ps ) -> th ) ) $= ( com23 impd ) ACBDABCDEFG $.
$}
${
ex.1 $e |- ( ( ph /\ ps ) -> ch ) $.
ex $p |- ( ph -> ( ps -> ch ) ) $= ( wn wi wa df-an sylbir expi ) ABCABEFEABGCABHDIJ $.
expcom $p |- ( ps -> ( ph -> ch ) ) $= ( ex com12 ) ABCABCDEF $.
$}
${
expd.1 $e |- ( ph -> ( ( ps /\ ch ) -> th ) ) $.
expdcom $p |- ( ps -> ( ch -> ( ph -> th ) ) ) $= ( wi wa com12 ex ) BCADFABCGDEHI $.
expd $p |- ( ph -> ( ps -> ( ch -> th ) ) ) $= ( expdcom com3r ) BCADABCDEFG $.
$}
${
expcomd.1 $e |- ( ph -> ( ( ps /\ ch ) -> th ) ) $.
expcomd $p |- ( ph -> ( ch -> ( ps -> th ) ) ) $= ( expd com23 ) ABCDABCDEFG $.
$}
${
imp31.1 $e |- ( ph -> ( ps -> ( ch -> th ) ) ) $.
imp31 $p |- ( ( ( ph /\ ps ) /\ ch ) -> th ) $= ( wa wi imp ) ABFCDABCDGEHH $.
imp32 $p |- ( ( ph /\ ( ps /\ ch ) ) -> th ) $= ( wa impd imp ) ABCFDABCDEGH $.
$}
${
exp31.1 $e |- ( ( ( ph /\ ps ) /\ ch ) -> th ) $.
exp31 $p |- ( ph -> ( ps -> ( ch -> th ) ) ) $= ( wi wa ex ) ABCDFABGCDEHH $.
$}
${
exp32.1 $e |- ( ( ph /\ ( ps /\ ch ) ) -> th ) $.
exp32 $p |- ( ph -> ( ps -> ( ch -> th ) ) ) $= ( wa ex expd ) ABCDABCFDEGH $.
$}
${
imp4.1 $e |- ( ph -> ( ps -> ( ch -> ( th -> ta ) ) ) ) $.
imp4b $p |- ( ( ph /\ ps ) -> ( ( ch /\ th ) -> ta ) ) $= ( wa wi imp impd ) ABGCDEABCDEHHFIJ $.
imp4a $p |- ( ph -> ( ps -> ( ( ch /\ th ) -> ta ) ) ) $= ( wa wi imp4b ex ) ABCDGEHABCDEFIJ $.
imp4c $p |- ( ph -> ( ( ( ps /\ ch ) /\ th ) -> ta ) ) $= ( wa wi impd ) ABCGDEABCDEHFII $.
imp4d $p |- ( ph -> ( ( ps /\ ( ch /\ th ) ) -> ta ) ) $= ( wa imp4a impd ) ABCDGEABCDEFHI $.
imp41 $p |- ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) -> ta ) $= ( wa wi imp imp31 ) ABGCDEABCDEHHFIJ $.
imp42 $p |- ( ( ( ph /\ ( ps /\ ch ) ) /\ th ) -> ta ) $= ( wa wi imp32 imp ) ABCGGDEABCDEHFIJ $.
imp43 $p |- ( ( ( ph /\ ps ) /\ ( ch /\ th ) ) -> ta ) $= ( wa imp4b imp ) ABGCDGEABCDEFHI $.
imp44 $p |- ( ( ph /\ ( ( ps /\ ch ) /\ th ) ) -> ta ) $= ( wa imp4c imp ) ABCGDGEABCDEFHI $.
imp45 $p |- ( ( ph /\ ( ps /\ ( ch /\ th ) ) ) -> ta ) $= ( wa imp4d imp ) ABCDGGEABCDEFHI $.
$}
${
exp4b.1 $e |- ( ( ph /\ ps ) -> ( ( ch /\ th ) -> ta ) ) $.
exp4b $p |- ( ph -> ( ps -> ( ch -> ( th -> ta ) ) ) ) $= ( wi wa expd ex ) ABCDEGGABHCDEFIJ $.
$}
${
exp4a.1 $e |- ( ph -> ( ps -> ( ( ch /\ th ) -> ta ) ) ) $.
exp4a $p |- ( ph -> ( ps -> ( ch -> ( th -> ta ) ) ) ) $= ( wa wi imp exp4b ) ABCDEABCDGEHFIJ $.
$}
${
exp4c.1 $e |- ( ph -> ( ( ( ps /\ ch ) /\ th ) -> ta ) ) $.
exp4c $p |- ( ph -> ( ps -> ( ch -> ( th -> ta ) ) ) ) $= ( wi wa expd ) ABCDEGABCHDEFII $.
$}
${
exp4d.1 $e |- ( ph -> ( ( ps /\ ( ch /\ th ) ) -> ta ) ) $.
exp4d $p |- ( ph -> ( ps -> ( ch -> ( th -> ta ) ) ) ) $= ( wa expd exp4a ) ABCDEABCDGEFHI $.
$}
${
exp41.1 $e |- ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) -> ta ) $.
exp41 $p |- ( ph -> ( ps -> ( ch -> ( th -> ta ) ) ) ) $= ( wi wa ex exp31 ) ABCDEGABHCHDEFIJ $.
$}
${
exp42.1 $e |- ( ( ( ph /\ ( ps /\ ch ) ) /\ th ) -> ta ) $.
exp42 $p |- ( ph -> ( ps -> ( ch -> ( th -> ta ) ) ) ) $= ( wi wa exp31 expd ) ABCDEGABCHDEFIJ $.
$}
${
exp43.1 $e |- ( ( ( ph /\ ps ) /\ ( ch /\ th ) ) -> ta ) $.
exp43 $p |- ( ph -> ( ps -> ( ch -> ( th -> ta ) ) ) ) $= ( wa ex exp4b ) ABCDEABGCDGEFHI $.
$}
${
exp44.1 $e |- ( ( ph /\ ( ( ps /\ ch ) /\ th ) ) -> ta ) $.
exp44 $p |- ( ph -> ( ps -> ( ch -> ( th -> ta ) ) ) ) $= ( wi wa exp32 expd ) ABCDEGABCHDEFIJ $.
$}
${
exp45.1 $e |- ( ( ph /\ ( ps /\ ( ch /\ th ) ) ) -> ta ) $.
exp45 $p |- ( ph -> ( ps -> ( ch -> ( th -> ta ) ) ) ) $= ( wa exp32 exp4a ) ABCDEABCDGEFHI $.
$}
${
imp5.1 $e |- ( ph -> ( ps -> ( ch -> ( th -> ( ta -> et ) ) ) ) ) $.
imp5d $p |- ( ( ( ph /\ ps ) /\ ch ) -> ( ( th /\ ta ) -> et ) ) $= ( wa wi imp31 impd ) ABHCHDEFABCDEFIIGJK $.
imp5a $p |- ( ph -> ( ps -> ( ch -> ( ( th /\ ta ) -> et ) ) ) ) $= ( wa wi imp5d exp31 ) ABCDEHFIABCDEFGJK $.
imp5g $p |- ( ( ph /\ ps ) -> ( ( ( ch /\ th ) /\ ta ) -> et ) ) $= ( wa wi imp4b impd ) ABHCDHEFABCDEFIGJK $.
imp55 $p |- ( ( ( ph /\ ( ps /\ ( ch /\ th ) ) ) /\ ta ) -> et ) $= ( wa wi imp4a imp42 ) ABCDHEFABCDEFIGJK $.
imp511 $p |- ( ( ph /\ ( ( ps /\ ( ch /\ th ) ) /\ ta ) ) -> et ) $= ( wa wi imp4a imp44 ) ABCDHEFABCDEFIGJK $.
$}
${
exp5c.1 $e |- ( ph -> ( ( ps /\ ch ) -> ( ( th /\ ta ) -> et ) ) ) $.
exp5c $p |- ( ph -> ( ps -> ( ch -> ( th -> ( ta -> et ) ) ) ) ) $= ( wi wa exp4a expd ) ABCDEFHHABCIDEFGJK $.
$}
${
exp5j.1 $e |- ( ph -> ( ( ( ( ps /\ ch ) /\ th ) /\ ta ) -> et ) ) $.
exp5j $p |- ( ph -> ( ps -> ( ch -> ( th -> ( ta -> et ) ) ) ) ) $= ( wi wa expd exp4c ) ABCDEFHABCIDIEFGJK $.
$}
${
exp5l.1 $e |- ( ph -> ( ( ( ps /\ ch ) /\ ( th /\ ta ) ) -> et ) ) $.
exp5l $p |- ( ph -> ( ps -> ( ch -> ( th -> ( ta -> et ) ) ) ) ) $= ( wa expd exp5c ) ABCDEFABCHDEHFGIJ $.
$}
${
exp53.1 $e |- ( ( ( ( ph /\ ps ) /\ ( ch /\ th ) ) /\ ta ) -> et ) $.
exp53 $p |- ( ph -> ( ps -> ( ch -> ( th -> ( ta -> et ) ) ) ) ) $= ( wi wa ex exp43 ) ABCDEFHABICDIIEFGJK $.
$}
pm3.3 $p |- ( ( ( ph /\ ps ) -> ch ) -> ( ph -> ( ps -> ch ) ) ) $= ( wa wi id expd ) ABDCEZABCHFG $.
pm3.31 $p |- ( ( ph -> ( ps -> ch ) ) -> ( ( ph /\ ps ) -> ch ) ) $= ( wi id impd ) ABCDDZABCGEF $.
impexp $p |- ( ( ( ph /\ ps ) -> ch ) <-> ( ph -> ( ps -> ch ) ) ) $= ( wa wi pm3.3 pm3.31 impbii ) ABDCEABCEEABCFABCGH $.
${
impancom.1 $e |- ( ( ph /\ ps ) -> ( ch -> th ) ) $.
impancom $p |- ( ( ph /\ ch ) -> ( ps -> th ) ) $= ( wi ex com23 imp ) ACBDFABCDABCDFEGHI $.
$}
${
expdimp.1 $e |- ( ph -> ( ( ps /\ ch ) -> th ) ) $.
expdimp $p |- ( ( ph /\ ps ) -> ( ch -> th ) ) $= ( wi expd imp ) ABCDFABCDEGH $.
$}
${
expimpd.1 $e |- ( ( ph /\ ps ) -> ( ch -> th ) ) $.
expimpd $p |- ( ph -> ( ( ps /\ ch ) -> th ) ) $= ( wi ex impd ) ABCDABCDFEGH $.
$}
${
impr.1 $e |- ( ( ph /\ ps ) -> ( ch -> th ) ) $.
impr $p |- ( ( ph /\ ( ps /\ ch ) ) -> th ) $= ( wi ex imp32 ) ABCDABCDFEGH $.
$}
${
impl.1 $e |- ( ph -> ( ( ps /\ ch ) -> th ) ) $.
impl $p |- ( ( ( ph /\ ps ) /\ ch ) -> th ) $= ( expd imp31 ) ABCDABCDEFG $.
$}
${
expr.1 $e |- ( ( ph /\ ( ps /\ ch ) ) -> th ) $.
expr $p |- ( ( ph /\ ps ) -> ( ch -> th ) ) $= ( wi exp32 imp ) ABCDFABCDEGH $.
$}
${
expl.1 $e |- ( ( ( ph /\ ps ) /\ ch ) -> th ) $.
expl $p |- ( ph -> ( ( ps /\ ch ) -> th ) ) $= ( exp31 impd ) ABCDABCDEFG $.
$}
${
ancoms.1 $e |- ( ( ph /\ ps ) -> ch ) $.
ancoms $p |- ( ( ps /\ ph ) -> ch ) $= ( expcom imp ) BACABCDEF $.
$}
pm3.22 $p |- ( ( ph /\ ps ) -> ( ps /\ ph ) ) $= ( wa id ancoms ) BABACZFDE $.
ancom $p |- ( ( ph /\ ps ) <-> ( ps /\ ph ) ) $= ( wa pm3.22 impbii ) ABCBACABDBADE $.
${
ancomd.1 $e |- ( ph -> ( ps /\ ch ) ) $.
ancomd $p |- ( ph -> ( ch /\ ps ) ) $= ( wa ancom sylib ) ABCECBEDBCFG $.
$}
${
biancomi.1 $e |- ( ph <-> ( ch /\ ps ) ) $.
biancomi $p |- ( ph <-> ( ps /\ ch ) ) $= ( wa ancom bitr4i ) ACBEBCEDBCFG $.
$}
${
biancomd.1 $e |- ( ph -> ( ps <-> ( th /\ ch ) ) ) $.
biancomd $p |- ( ph -> ( ps <-> ( ch /\ th ) ) ) $= ( wa ancom bitrdi ) ABDCFCDFEDCGH $.
$}
ancomst $p |- ( ( ( ph /\ ps ) -> ch ) <-> ( ( ps /\ ph ) -> ch ) ) $= ( wa ancom imbi1i ) ABDBADCABEF $.
${
ancomsd.1 $e |- ( ph -> ( ( ps /\ ch ) -> th ) ) $.
ancomsd $p |- ( ph -> ( ( ch /\ ps ) -> th ) ) $= ( expcomd impd ) ACBDABCDEFG $.
$}
${
anasss.1 $e |- ( ( ( ph /\ ps ) /\ ch ) -> th ) $.
anasss $p |- ( ( ph /\ ( ps /\ ch ) ) -> th ) $= ( exp31 imp32 ) ABCDABCDEFG $.
$}
${
anassrs.1 $e |- ( ( ph /\ ( ps /\ ch ) ) -> th ) $.
anassrs $p |- ( ( ( ph /\ ps ) /\ ch ) -> th ) $= ( exp32 imp31 ) ABCDABCDEFG $.
$}
anass $p |- ( ( ( ph /\ ps ) /\ ch ) <-> ( ph /\ ( ps /\ ch ) ) ) $= ( wa id anassrs anasss impbii ) ABDCDZABCDDZABCJJEFABCIIEGH $.
pm3.2 $p |- ( ph -> ( ps -> ( ph /\ ps ) ) ) $= ( wa id ex ) ABABCZFDE $.
${
pm3.2i.1 $e |- ph $.
pm3.2i.2 $e |- ps $.
pm3.2i $p |- ( ph /\ ps ) $= ( wa pm3.2 mp2 ) ABABECDABFG $.
$}
pm3.21 $p |- ( ph -> ( ps -> ( ps /\ ph ) ) ) $= ( wa id expcom ) BABACZFDE $.
pm3.43i $p |- ( ( ph -> ps ) -> ( ( ph -> ch ) -> ( ph -> ( ps /\ ch ) ) ) ) $= ( wa pm3.2 imim3i ) BCBCDABCEF $.
pm3.43 $p |- ( ( ( ph -> ps ) /\ ( ph -> ch ) ) -> ( ph -> ( ps /\ ch ) ) ) $= ( wi wa pm3.43i imp ) ABDACDABCEDABCFG $.
dfbi2 $p |- ( ( ph <-> ps ) <-> ( ( ph -> ps ) /\ ( ps -> ph ) ) ) $= ( wb wi wn wa dfbi1 df-an bitr4i ) ABCABDZBADZEDEJKFABGJKHI $.
dfbi $p |- ( ( ( ph <-> ps ) -> ( ( ph -> ps ) /\ ( ps -> ph ) ) ) /\ ( ( ( ph -> ps ) /\ ( ps -> ph ) ) -> ( ph <-> ps ) ) ) $= ( wb wi wa dfbi2 mpbi ) ABCZABDBADEZCHIDIHDEABFHIFG $.
${
biimpa.1 $e |- ( ph -> ( ps <-> ch ) ) $.
biimpa $p |- ( ( ph /\ ps ) -> ch ) $= ( biimpd imp ) ABCABCDEF $.
biimpar $p |- ( ( ph /\ ch ) -> ps ) $= ( biimprd imp ) ACBABCDEF $.
biimpac $p |- ( ( ps /\ ph ) -> ch ) $= ( biimpcd imp ) BACABCDEF $.
biimparc $p |- ( ( ch /\ ph ) -> ps ) $= ( biimprcd imp ) CABABCDEF $.
$}
${
adantr.1 $e |- ( ph -> ps ) $.
adantr $p |- ( ( ph /\ ch ) -> ps ) $= ( a1d imp ) ACBABCDEF $.
$}
${
adantl.1 $e |- ( ph -> ps ) $.
adantl $p |- ( ( ch /\ ph ) -> ps ) $= ( adantr ancoms ) ACBABCDEF $.
$}
simpl $p |- ( ( ph /\ ps ) -> ph ) $= ( id adantr ) AABACD $.
${
simpli.1 $e |- ( ph /\ ps ) $.
simpli $p |- ph $= ( wa simpl ax-mp ) ABDACABEF $.
$}
simpr $p |- ( ( ph /\ ps ) -> ps ) $= ( id adantl ) BBABCD $.
${
simpri.1 $e |- ( ph /\ ps ) $.
simpri $p |- ps $= ( wa simpr ax-mp ) ABDBCABEF $.
$}
${
intnan.1 $e |- -. ph $.
intnan $p |- -. ( ps /\ ph ) $= ( wa simpr mto ) BADACBAEF $.
intnanr $p |- -. ( ph /\ ps ) $= ( wa simpl mto ) ABDACABEF $.
$}
${
intnand.1 $e |- ( ph -> -. ps ) $.
intnand $p |- ( ph -> -. ( ch /\ ps ) ) $= ( wa simpr nsyl ) ABCBEDCBFG $.
intnanrd $p |- ( ph -> -. ( ps /\ ch ) ) $= ( wa simpl nsyl ) ABBCEDBCFG $.
$}
${
adantld.1 $e |- ( ph -> ( ps -> ch ) ) $.
adantld $p |- ( ph -> ( ( th /\ ps ) -> ch ) ) $= ( wa simpr syl5 ) DBFBACDBGEH $.
$}
${
adantrd.1 $e |- ( ph -> ( ps -> ch ) ) $.
adantrd $p |- ( ph -> ( ( ps /\ th ) -> ch ) ) $= ( wa simpl syl5 ) BDFBACBDGEH $.
$}
pm3.41 $p |- ( ( ph -> ch ) -> ( ( ph /\ ps ) -> ch ) ) $= ( wa simpl imim1i ) ABDACABEF $.
pm3.42 $p |- ( ( ps -> ch ) -> ( ( ph /\ ps ) -> ch ) ) $= ( wa simpr imim1i ) ABDBCABEF $.
${
simpld.1 $e |- ( ph -> ( ps /\ ch ) ) $.
simpld $p |- ( ph -> ps ) $= ( wa simpl syl ) ABCEBDBCFG $.
$}
${
simprd.1 $e |- ( ph -> ( ps /\ ch ) ) $.
simprd $p |- ( ph -> ch ) $= ( ancomd simpld ) ACBABCDEF $.
$}
${
simplbi.1 $e |- ( ph <-> ( ps /\ ch ) ) $.
simplbi $p |- ( ph -> ps ) $= ( wa biimpi simpld ) ABCABCEDFG $.
$}
${
simprbi.1 $e |- ( ph <-> ( ps /\ ch ) ) $.
simprbi $p |- ( ph -> ch ) $= ( wa biimpi simprd ) ABCABCEDFG $.
$}
${
simplbda.1 $e |- ( ph -> ( ps <-> ( ch /\ th ) ) ) $.
simprbda $p |- ( ( ph /\ ps ) -> ch ) $= ( wa biimpa simpld ) ABFCDABCDFEGH $.
simplbda $p |- ( ( ph /\ ps ) -> th ) $= ( wa biimpa simprd ) ABFCDABCDFEGH $.
$}
${
simplbi2.1 $e |- ( ph <-> ( ps /\ ch ) ) $.
simplbi2 $p |- ( ps -> ( ch -> ph ) ) $= ( wa biimpri ex ) BCAABCEDFG $.
$}
simplbi2comt $p |- ( ( ph <-> ( ps /\ ch ) ) -> ( ch -> ( ps -> ph ) ) ) $= ( wa wb biimpr expcomd ) ABCDZEBCAAHFG $.
${
simplbi2com.1 $e |- ( ph <-> ( ps /\ ch ) ) $.
simplbi2com $p |- ( ch -> ( ps -> ph ) ) $= ( simplbi2 com12 ) BCAABCDEF $.
$}
${
birani.1 $e |- ( ph <-> ps ) $.
birani $p |- ( ( ph /\ ch ) -> ps ) $= ( biimpi adantr ) ABCABDEF $.
bilani $p |- ( ( ch /\ ph ) -> ps ) $= ( biimpi adantl ) ABCABDEF $.
biranri $p |- ( ( ps /\ ch ) -> ph ) $= ( biimpri adantr ) BACABDEF $.
bilanri $p |- ( ( ch /\ ps ) -> ph ) $= ( biimpri adantl ) BACABDEF $.
$}
${
simpl2im.1 $e |- ( ph -> ( ps /\ ch ) ) $.
simpl2im.2 $e |- ( ch -> th ) $.
simpl2im $p |- ( ph -> th ) $= ( simprd syl ) ACDABCEGFH $.
$}
${
simplbiim.1 $e |- ( ph <-> ( ps /\ ch ) ) $.
simplbiim.2 $e |- ( ch -> th ) $.
simplbiim $p |- ( ph -> th ) $= ( simprbi syl ) ACDABCEGFH $.
$}
${
impel.1 $e |- ( ph -> ( ps -> ch ) ) $.
impel.2 $e |- ( th -> ps ) $.
impel $p |- ( ( ph /\ th ) -> ch ) $= ( syl5 imp ) ADCDBACFEGH $.
$}
${
mpan9.1 $e |- ( ph -> ps ) $.
mpan9.2 $e |- ( ch -> ( ps -> th ) ) $.
mpan9 $p |- ( ( ph /\ ch ) -> th ) $= ( syl5 impcom ) CADABCDEFGH $.
$}
${
sylan9.1 $e |- ( ph -> ( ps -> ch ) ) $.
sylan9.2 $e |- ( th -> ( ch -> ta ) ) $.
sylan9 $p |- ( ( ph /\ th ) -> ( ps -> ta ) ) $= ( wi syl9 imp ) ADBEHABCDEFGIJ $.
$}
${
sylan9r.1 $e |- ( ph -> ( ps -> ch ) ) $.
sylan9r.2 $e |- ( th -> ( ch -> ta ) ) $.
sylan9r $p |- ( ( th /\ ph ) -> ( ps -> ta ) ) $= ( wi syl9r imp ) DABEHABCDEFGIJ $.
$}
${
sylan9bb.1 $e |- ( ph -> ( ps <-> ch ) ) $.
sylan9bb.2 $e |- ( th -> ( ch <-> ta ) ) $.
sylan9bb $p |- ( ( ph /\ th ) -> ( ps <-> ta ) ) $= ( wa wb adantr adantl bitrd ) ADHBCEABCIDFJDCEIAGKL $.
$}
${
sylan9bbr.1 $e |- ( ph -> ( ps <-> ch ) ) $.
sylan9bbr.2 $e |- ( th -> ( ch <-> ta ) ) $.
sylan9bbr $p |- ( ( th /\ ph ) -> ( ps <-> ta ) ) $= ( wb sylan9bb ancoms ) ADBEHABCDEFGIJ $.
$}
${
jca.1 $e |- ( ph -> ps ) $.
jca.2 $e |- ( ph -> ch ) $.
jca $p |- ( ph -> ( ps /\ ch ) ) $= ( wa pm3.2 sylc ) ABCBCFDEBCGH $.
$}
${
jcad.1 $e |- ( ph -> ( ps -> ch ) ) $.
jcad.2 $e |- ( ph -> ( ps -> th ) ) $.
jcad $p |- ( ph -> ( ps -> ( ch /\ th ) ) ) $= ( wa pm3.2 syl6c ) ABCDCDGEFCDHI $.
$}
${
jca2.1 $e |- ( ph -> ( ps -> ch ) ) $.
jca2.2 $e |- ( ps -> th ) $.
jca2 $p |- ( ph -> ( ps -> ( ch /\ th ) ) ) $= ( wi a1i jcad ) ABCDEBDGAFHI $.
$}
${
jca31.1 $e |- ( ph -> ps ) $.
jca31.2 $e |- ( ph -> ch ) $.
jca31.3 $e |- ( ph -> th ) $.
jca31 $p |- ( ph -> ( ( ps /\ ch ) /\ th ) ) $= ( wa jca ) ABCHDABCEFIGI $.
jca32 $p |- ( ph -> ( ps /\ ( ch /\ th ) ) ) $= ( wa jca ) ABCDHEACDFGII $.
$}
${
jcai.1 $e |- ( ph -> ps ) $.
jcai.2 $e |- ( ph -> ( ps -> ch ) ) $.
jcai $p |- ( ph -> ( ps /\ ch ) ) $= ( mpd jca ) ABCDABCDEFG $.
$}
jcab $p |- ( ( ph -> ( ps /\ ch ) ) <-> ( ( ph -> ps ) /\ ( ph -> ch ) ) ) $= ( wa wi simpl imim2i simpr jca pm3.43 impbii ) ABCDZEZABEZACEZDMNOLBABCFGLC ABCHGIABCJK $.
pm4.76 $p |- ( ( ( ph -> ps ) /\ ( ph -> ch ) ) <-> ( ph -> ( ps /\ ch ) ) ) $= ( wa wi jcab bicomi ) ABCDEABEACEDABCFG $.
${
jctil.1 $e |- ( ph -> ps ) $.
jctil.2 $e |- ch $.
jctil $p |- ( ph -> ( ch /\ ps ) ) $= ( a1i jca ) ACBCAEFDG $.
jctir $p |- ( ph -> ( ps /\ ch ) ) $= ( a1i jca ) ABCDCAEFG $.
$}
${
jccir.1 $e |- ( ph -> ps ) $.
jccir.2 $e |- ( ps -> ch ) $.
jccir $p |- ( ph -> ( ps /\ ch ) ) $= ( syl jca ) ABCDABCDEFG $.
jccil $p |- ( ph -> ( ch /\ ps ) ) $= ( jccir ancomd ) ABCABCDEFG $.
$}
${
jctl.1 $e |- ps $.
jctl $p |- ( ph -> ( ps /\ ph ) ) $= ( id jctil ) AABADCE $.
jctr $p |- ( ph -> ( ph /\ ps ) ) $= ( id jctir ) AABADCE $.
$}
${
jctild.1 $e |- ( ph -> ( ps -> ch ) ) $.
jctild.2 $e |- ( ph -> th ) $.
jctild $p |- ( ph -> ( ps -> ( th /\ ch ) ) ) $= ( a1d jcad ) ABDCADBFGEH $.
$}
${
jctird.1 $e |- ( ph -> ( ps -> ch ) ) $.
jctird.2 $e |- ( ph -> th ) $.
jctird $p |- ( ph -> ( ps -> ( ch /\ th ) ) ) $= ( a1d jcad ) ABCDEADBFGH $.
$}
iba $p |- ( ph -> ( ps <-> ( ps /\ ph ) ) ) $= ( wa pm3.21 simpl impbid1 ) ABBACABDBAEF $.
ibar $p |- ( ph -> ( ps <-> ( ph /\ ps ) ) ) $= ( iba biancomd ) ABABABCD $.
${
biantru.1 $e |- ph $.
biantru $p |- ( ps <-> ( ps /\ ph ) ) $= ( wa wb iba ax-mp ) ABBADECABFG $.
$}
${
biantrur.1 $e |- ph $.
biantrur $p |- ( ps <-> ( ph /\ ps ) ) $= ( biantru biancomi ) BABABCDE $.
$}
${
biantrud.1 $e |- ( ph -> ps ) $.
biantrud $p |- ( ph -> ( ch <-> ( ch /\ ps ) ) ) $= ( wa wb iba syl ) ABCCBEFDBCGH $.
biantrurd $p |- ( ph -> ( ch <-> ( ps /\ ch ) ) ) $= ( wa wb ibar syl ) ABCBCEFDBCGH $.
$}
${
bianfi.1 $e |- -. ph $.
bianfi $p |- ( ph <-> ( ps /\ ph ) ) $= ( wa intnan 2false ) ABADCABCEF $.
$}
${
bianfd.1 $e |- ( ph -> -. ps ) $.
bianfd $p |- ( ph -> ( ps <-> ( ps /\ ch ) ) ) $= ( wa intnanrd 2falsed ) ABBCEDABCDFG $.
$}
${
baib.1 $e |- ( ph <-> ( ps /\ ch ) ) $.
baib $p |- ( ps -> ( ph <-> ch ) ) $= ( wa ibar bitr4id ) BABCECDBCFG $.
baibr $p |- ( ps -> ( ch <-> ph ) ) $= ( baib bicomd ) BACABCDEF $.
rbaibr $p |- ( ch -> ( ps <-> ph ) ) $= ( biancomi baibr ) ACBACBDEF $.
rbaib $p |- ( ch -> ( ph <-> ps ) ) $= ( rbaibr bicomd ) CBAABCDEF $.
$}
${
baibd.1 $e |- ( ph -> ( ps <-> ( ch /\ th ) ) ) $.
baibd $p |- ( ( ph /\ ch ) -> ( ps <-> th ) ) $= ( wa ibar bicomd sylan9bb ) ABCDFZCDECDJCDGHI $.
rbaibd $p |- ( ( ph /\ th ) -> ( ps <-> ch ) ) $= ( biancomd baibd ) ABDCABDCEFG $.
$}
${
bianabs.1 $e |- ( ph -> ( ps <-> ( ph /\ ch ) ) ) $.
bianabs $p |- ( ph -> ( ps <-> ch ) ) $= ( wa ibar bitr4d ) ABACECDACFG $.
$}
pm5.44 $p |- ( ( ph -> ps ) -> ( ( ph -> ch ) <-> ( ph -> ( ps /\ ch ) ) ) ) $= ( wa wi jcab baibr ) ABCDEABEACEABCFG $.
pm5.42 $p |- ( ( ph -> ( ps -> ch ) ) <-> ( ph -> ( ps -> ( ph /\ ch ) ) ) ) $= ( wi wa ibar imbi2d pm5.74i ) ABCDBACEZDACIBACFGH $.
ancl $p |- ( ( ph -> ps ) -> ( ph -> ( ph /\ ps ) ) ) $= ( wa pm3.2 a2i ) ABABCABDE $.
anclb $p |- ( ( ph -> ps ) <-> ( ph -> ( ph /\ ps ) ) ) $= ( wa ibar pm5.74i ) ABABCABDE $.
ancr $p |- ( ( ph -> ps ) -> ( ph -> ( ps /\ ph ) ) ) $= ( wa pm3.21 a2i ) ABBACABDE $.
ancrb $p |- ( ( ph -> ps ) <-> ( ph -> ( ps /\ ph ) ) ) $= ( wa iba pm5.74i ) ABBACABDE $.
${
ancli.1 $e |- ( ph -> ps ) $.
ancli $p |- ( ph -> ( ph /\ ps ) ) $= ( id jca ) AABADCE $.
$}
${
ancri.1 $e |- ( ph -> ps ) $.
ancri $p |- ( ph -> ( ps /\ ph ) ) $= ( id jca ) ABACADE $.
$}
${
ancld.1 $e |- ( ph -> ( ps -> ch ) ) $.
ancld $p |- ( ph -> ( ps -> ( ps /\ ch ) ) ) $= ( idd jcad ) ABBCABEDF $.
$}
${
ancrd.1 $e |- ( ph -> ( ps -> ch ) ) $.
ancrd $p |- ( ph -> ( ps -> ( ch /\ ps ) ) ) $= ( idd jcad ) ABCBDABEF $.
$}
${
impac.1 $e |- ( ph -> ( ps -> ch ) ) $.
impac $p |- ( ( ph /\ ps ) -> ( ch /\ ps ) ) $= ( wa ancrd imp ) ABCBEABCDFG $.
$}
anc2l $p |- ( ( ph -> ( ps -> ch ) ) -> ( ph -> ( ps -> ( ph /\ ch ) ) ) ) $= ( wi wa pm5.42 biimpi ) ABCDDABACEDDABCFG $.
anc2r $p |- ( ( ph -> ( ps -> ch ) ) -> ( ph -> ( ps -> ( ch /\ ph ) ) ) ) $= ( wi wa pm3.21 imim2d a2i ) ABCDBCAEZDACIBACFGH $.
${
anc2li.1 $e |- ( ph -> ( ps -> ch ) ) $.
anc2li $p |- ( ph -> ( ps -> ( ph /\ ch ) ) ) $= ( id jctild ) ABCADAEF $.
$}
${
anc2ri.1 $e |- ( ph -> ( ps -> ch ) ) $.
anc2ri $p |- ( ph -> ( ps -> ( ch /\ ph ) ) ) $= ( id jctird ) ABCADAEF $.
$}
pm4.71 $p |- ( ( ph -> ps ) <-> ( ph <-> ( ph /\ ps ) ) ) $= ( wa wi wb simpl biantru anclb dfbi2 3bitr4i ) AABCZDZLKADZCABDAKEMLABFGABH AKIJ $.
pm4.71r $p |- ( ( ph -> ps ) <-> ( ph <-> ( ps /\ ph ) ) ) $= ( wi wa wb pm4.71 ancom bibi2i bitri ) ABCAABDZEABADZEABFJKAABGHI $.
${
pm4.71i.1 $e |- ( ph -> ps ) $.
pm4.71i $p |- ( ph <-> ( ph /\ ps ) ) $= ( wi wa wb pm4.71 mpbi ) ABDAABEFCABGH $.
$}
${
pm4.71ri.1 $e |- ( ph -> ps ) $.
pm4.71ri $p |- ( ph <-> ( ps /\ ph ) ) $= ( pm4.71i biancomi ) ABAABCDE $.
$}
${
pm4.71rd.1 $e |- ( ph -> ( ps -> ch ) ) $.
pm4.71d $p |- ( ph -> ( ps <-> ( ps /\ ch ) ) ) $= ( wi wa wb pm4.71 sylib ) ABCEBBCFGDBCHI $.
pm4.71rd $p |- ( ph -> ( ps <-> ( ch /\ ps ) ) ) $= ( pm4.71d biancomd ) ABCBABCDEF $.
$}
${
pm4.71da.1 $e |- ( ph -> ( ps <-> ch ) ) $.
pm4.71da $p |- ( ph -> ( ps <-> ( ps /\ ch ) ) ) $= ( biimpd pm4.71d ) ABCABCDEF $.
$}
pm4.24 $p |- ( ph <-> ( ph /\ ph ) ) $= ( id pm4.71i ) AAABC $.
anidm $p |- ( ( ph /\ ph ) <-> ph ) $= ( wa pm4.24 bicomi ) AAABACD $.
anidmdbi $p |- ( ( ph -> ( ps /\ ps ) ) <-> ( ph -> ps ) ) $= ( wa anidm imbi2i ) BBCBABDE $.
${
anidms.1 $e |- ( ( ph /\ ph ) -> ps ) $.
anidms $p |- ( ph -> ps ) $= ( ex pm2.43i ) ABAABCDE $.
$}
imdistan $p |- ( ( ph -> ( ps -> ch ) ) <-> ( ( ph /\ ps ) -> ( ph /\ ch ) ) ) $= ( wi wa pm5.42 impexp bitr4i ) ABCDDABACEZDDABEIDABCFABIGH $.
${
imdistani.1 $e |- ( ph -> ( ps -> ch ) ) $.
imdistani $p |- ( ( ph /\ ps ) -> ( ph /\ ch ) ) $= ( wa anc2li imp ) ABACEABCDFG $.
$}
${
imdistanri.1 $e |- ( ph -> ( ps -> ch ) ) $.
imdistanri $p |- ( ( ps /\ ph ) -> ( ch /\ ph ) ) $= ( com12 impac ) BACABCDEF $.
$}
${
imdistand.1 $e |- ( ph -> ( ps -> ( ch -> th ) ) ) $.
imdistand $p |- ( ph -> ( ( ps /\ ch ) -> ( ps /\ th ) ) ) $= ( wi wa imdistan sylib ) ABCDFFBCGBDGFEBCDHI $.
$}
${
imdistanda.1 $e |- ( ( ph /\ ps ) -> ( ch -> th ) ) $.
imdistanda $p |- ( ph -> ( ( ps /\ ch ) -> ( ps /\ th ) ) ) $= ( wi ex imdistand ) ABCDABCDFEGH $.
$}
pm5.3 $p |- ( ( ( ph /\ ps ) -> ch ) <-> ( ( ph /\ ps ) -> ( ph /\ ch ) ) ) $= ( wa simpl biantrurd pm5.74i ) ABDZCACDHACABEFG $.
pm5.32 $p |- ( ( ph -> ( ps <-> ch ) ) <-> ( ( ph /\ ps ) <-> ( ph /\ ch ) ) ) $= ( wb wi wn wa notbi imbi2i pm5.74 3bitri df-an bibi12i bitr4i ) ABCDZEZABFZ EZFZACFZEZFZDZABGZACGZDPAQTDZERUADUCOUFABCHIAQTJRUAHKUDSUEUBABLACLMN $.
${
pm5.32i.1 $e |- ( ph -> ( ps <-> ch ) ) $.
pm5.32i $p |- ( ( ph /\ ps ) <-> ( ph /\ ch ) ) $= ( wb wi wa pm5.32 mpbi ) ABCEFABGACGEDABCHI $.
pm5.32ri $p |- ( ( ps /\ ph ) <-> ( ch /\ ph ) ) $= ( wa pm5.32i ancom 3bitr4i ) ABEACEBAECAEABCDFBAGCAGH $.
$}
${
bianim.1 $e |- ( ph <-> ( ps /\ ch ) ) $.
bianim.2 $e |- ( ch -> ( ps <-> th ) ) $.
bianim $p |- ( ph <-> ( th /\ ch ) ) $= ( wa pm5.32ri bitri ) ABCGDCGECBDFHI $.
$}
${
pm5.32d.1 $e |- ( ph -> ( ps -> ( ch <-> th ) ) ) $.
pm5.32d $p |- ( ph -> ( ( ps /\ ch ) <-> ( ps /\ th ) ) ) $= ( wb wi wa pm5.32 sylib ) ABCDFGBCHBDHFEBCDIJ $.
pm5.32rd $p |- ( ph -> ( ( ch /\ ps ) <-> ( th /\ ps ) ) ) $= ( wa pm5.32d ancom 3bitr4g ) ABCFBDFCBFDBFABCDEGCBHDBHI $.
$}
${
pm5.32da.1 $e |- ( ( ph /\ ps ) -> ( ch <-> th ) ) $.
pm5.32da $p |- ( ph -> ( ( ps /\ ch ) <-> ( ps /\ th ) ) ) $= ( wb ex pm5.32d ) ABCDABCDFEGH $.
$}
${
bian1d.1 $e |- ( ph -> ( ps <-> ( ch /\ th ) ) ) $.
bian1d $p |- ( ph -> ( ( ch /\ ps ) <-> ( ch /\ th ) ) ) $= ( baibd pm5.32da ) ACBDABCDEFG $.
$}
${
sylan.1 $e |- ( ph -> ps ) $.
sylan.2 $e |- ( ( ps /\ ch ) -> th ) $.
sylan $p |- ( ( ph /\ ch ) -> th ) $= ( expcom mpan9 ) ABCDEBCDFGH $.
$}
${
sylanb.1 $e |- ( ph <-> ps ) $.
sylanb.2 $e |- ( ( ps /\ ch ) -> th ) $.
sylanb $p |- ( ( ph /\ ch ) -> th ) $= ( biimpi sylan ) ABCDABEGFH $.
$}
${
sylanbr.1 $e |- ( ps <-> ph ) $.
sylanbr.2 $e |- ( ( ps /\ ch ) -> th ) $.
sylanbr $p |- ( ( ph /\ ch ) -> th ) $= ( biimpri sylan ) ABCDBAEGFH $.
$}
${
sylanbrc.1 $e |- ( ph -> ps ) $.
sylanbrc.2 $e |- ( ph -> ch ) $.
sylanbrc.3 $e |- ( th <-> ( ps /\ ch ) ) $.
sylanbrc $p |- ( ph -> th ) $= ( wa jca sylibr ) ABCHDABCEFIGJ $.
$}
${
syl2anc.1 $e |- ( ph -> ps ) $.
syl2anc.2 $e |- ( ph -> ch ) $.
syl2anc.3 $e |- ( ( ps /\ ch ) -> th ) $.
syl2anc $p |- ( ph -> th ) $= ( ex sylc ) ABCDEFBCDGHI $.
$}
${
syl2anc2.1 $e |- ( ph -> ps ) $.
syl2anc2.2 $e |- ( ps -> ch ) $.
syl2anc2.3 $e |- ( ( ps /\ ch ) -> th ) $.
syl2anc2 $p |- ( ph -> th ) $= ( syl syl2anc ) ABCDEABCEFHGI $.
$}
${
sylancl.1 $e |- ( ph -> ps ) $.
sylancl.2 $e |- ch $.
sylancl.3 $e |- ( ( ps /\ ch ) -> th ) $.
sylancl $p |- ( ph -> th ) $= ( a1i syl2anc ) ABCDECAFHGI $.
$}
${
sylancr.1 $e |- ps $.
sylancr.2 $e |- ( ph -> ch ) $.
sylancr.3 $e |- ( ( ps /\ ch ) -> th ) $.
sylancr $p |- ( ph -> th ) $= ( a1i syl2anc ) ABCDBAEHFGI $.
$}
${
sylancom.1 $e |- ( ( ph /\ ps ) -> ch ) $.
sylancom.2 $e |- ( ( ch /\ ps ) -> th ) $.
sylancom $p |- ( ( ph /\ ps ) -> th ) $= ( wa simpr syl2anc ) ABGCBDEABHFI $.
$}
${
sylanblc.1 $e |- ( ph -> ps ) $.
sylanblc.2 $e |- ch $.
sylanblc.3 $e |- ( ( ps /\ ch ) <-> th ) $.
sylanblc $p |- ( ph -> th ) $= ( wa biimpi sylancl ) ABCDEFBCHDGIJ $.
$}
${
sylanblrc.1 $e |- ( ph -> ps ) $.
sylanblrc.2 $e |- ch $.
sylanblrc.3 $e |- ( th <-> ( ps /\ ch ) ) $.
sylanblrc $p |- ( ph -> th ) $= ( a1i sylanbrc ) ABCDECAFHGI $.
$}
${
syldan.1 $e |- ( ( ph /\ ps ) -> ch ) $.
syldan.2 $e |- ( ( ph /\ ch ) -> th ) $.
syldan $p |- ( ( ph /\ ps ) -> th ) $= ( wa simpl syl2anc ) ABGACDABHEFI $.
$}
${
sylbida.1 $e |- ( ph -> ( ps <-> ch ) ) $.
sylbida.2 $e |- ( ( ph /\ ch ) -> th ) $.
sylbida $p |- ( ( ph /\ ps ) -> th ) $= ( biimpa syldan ) ABCDABCEGFH $.
$}
${
sylan2.1 $e |- ( ph -> ch ) $.
sylan2.2 $e |- ( ( ps /\ ch ) -> th ) $.
sylan2 $p |- ( ( ps /\ ph ) -> th ) $= ( adantl syldan ) BACDACBEGFH $.
$}
${
sylan2b.1 $e |- ( ph <-> ch ) $.
sylan2b.2 $e |- ( ( ps /\ ch ) -> th ) $.
sylan2b $p |- ( ( ps /\ ph ) -> th ) $= ( biimpi sylan2 ) ABCDACEGFH $.
$}
${
sylan2br.1 $e |- ( ch <-> ph ) $.
sylan2br.2 $e |- ( ( ps /\ ch ) -> th ) $.
sylan2br $p |- ( ( ps /\ ph ) -> th ) $= ( biimpri sylan2 ) ABCDCAEGFH $.
$}
${
syl2an.1 $e |- ( ph -> ps ) $.
syl2an.2 $e |- ( ta -> ch ) $.
syl2an.3 $e |- ( ( ps /\ ch ) -> th ) $.
syl2an $p |- ( ( ph /\ ta ) -> th ) $= ( sylan sylan2 ) EACDGABCDFHIJ $.
syl2anr $p |- ( ( ta /\ ph ) -> th ) $= ( syl2an ancoms ) AEDABCDEFGHIJ $.
$}
${
syl2anb.1 $e |- ( ph <-> ps ) $.
syl2anb.2 $e |- ( ta <-> ch ) $.
syl2anb.3 $e |- ( ( ps /\ ch ) -> th ) $.
syl2anb $p |- ( ( ph /\ ta ) -> th ) $= ( sylanb sylan2b ) EACDGABCDFHIJ $.
$}
${
syl2anbr.1 $e |- ( ps <-> ph ) $.
syl2anbr.2 $e |- ( ch <-> ta ) $.
syl2anbr.3 $e |- ( ( ps /\ ch ) -> th ) $.
syl2anbr $p |- ( ( ph /\ ta ) -> th ) $= ( sylanbr sylan2br ) EACDGABCDFHIJ $.
$}
${
sylancb.1 $e |- ( ph <-> ps ) $.
sylancb.2 $e |- ( ph <-> ch ) $.
sylancb.3 $e |- ( ( ps /\ ch ) -> th ) $.
sylancb $p |- ( ph -> th ) $= ( syl2anb anidms ) ADABCDAEFGHI $.
$}
${
sylancbr.1 $e |- ( ps <-> ph ) $.
sylancbr.2 $e |- ( ch <-> ph ) $.
sylancbr.3 $e |- ( ( ps /\ ch ) -> th ) $.
sylancbr $p |- ( ph -> th ) $= ( syl2anbr anidms ) ADABCDAEFGHI $.
$}
${
syldanl.1 $e |- ( ( ph /\ ps ) -> ch ) $.
syldanl.2 $e |- ( ( ( ph /\ ch ) /\ th ) -> ta ) $.
syldanl $p |- ( ( ( ph /\ ps ) /\ th ) -> ta ) $= ( wa ex imdistani sylan ) ABHACHDEABCABCFIJGK $.
$}
${
syland.1 $e |- ( ph -> ( ps -> ch ) ) $.
syland.2 $e |- ( ph -> ( ( ch /\ th ) -> ta ) ) $.
syland $p |- ( ph -> ( ( ps /\ th ) -> ta ) ) $= ( wi expd syld impd ) ABDEABCDEHFACDEGIJK $.
$}
${
sylani.1 $e |- ( ph -> ch ) $.
sylani.2 $e |- ( ps -> ( ( ch /\ th ) -> ta ) ) $.
sylani $p |- ( ps -> ( ( ph /\ th ) -> ta ) ) $= ( wi a1i syland ) BACDEACHBFIGJ $.
$}
${
sylan2d.1 $e |- ( ph -> ( ps -> ch ) ) $.
sylan2d.2 $e |- ( ph -> ( ( th /\ ch ) -> ta ) ) $.
sylan2d $p |- ( ph -> ( ( th /\ ps ) -> ta ) ) $= ( ancomsd syland ) ABDEABCDEFADCEGHIH $.
$}
${
sylan2i.1 $e |- ( ph -> th ) $.
sylan2i.2 $e |- ( ps -> ( ( ch /\ th ) -> ta ) ) $.
sylan2i $p |- ( ps -> ( ( ch /\ ph ) -> ta ) ) $= ( wi a1i sylan2d ) BADCEADHBFIGJ $.
$}
${
syl2ani.1 $e |- ( ph -> ch ) $.
syl2ani.2 $e |- ( et -> th ) $.
syl2ani.3 $e |- ( ps -> ( ( ch /\ th ) -> ta ) ) $.
syl2ani $p |- ( ps -> ( ( ph /\ et ) -> ta ) ) $= ( sylan2i sylani ) ABCFEGFBCDEHIJK $.
$}
${
syl2and.1 $e |- ( ph -> ( ps -> ch ) ) $.
syl2and.2 $e |- ( ph -> ( th -> ta ) ) $.
syl2and.3 $e |- ( ph -> ( ( ch /\ ta ) -> et ) ) $.
syl2and $p |- ( ph -> ( ( ps /\ th ) -> et ) ) $= ( sylan2d syland ) ABCDFGADECFHIJK $.
$}
${
anim12d.1 $e |- ( ph -> ( ps -> ch ) ) $.
anim12d.2 $e |- ( ph -> ( th -> ta ) ) $.
anim12d $p |- ( ph -> ( ( ps /\ th ) -> ( ch /\ ta ) ) ) $= ( wa idd syl2and ) ABCDECEHZFGAKIJ $.
$}
${
anim12d1.1 $e |- ( ph -> ( ps -> ch ) ) $.
anim12d1.2 $e |- ( th -> ta ) $.
anim12d1 $p |- ( ph -> ( ( ps /\ th ) -> ( ch /\ ta ) ) ) $= ( wi a1i anim12d ) ABCDEFDEHAGIJ $.
$}
${
anim1d.1 $e |- ( ph -> ( ps -> ch ) ) $.
anim1d $p |- ( ph -> ( ( ps /\ th ) -> ( ch /\ th ) ) ) $= ( idd anim12d ) ABCDDEADFG $.
anim2d $p |- ( ph -> ( ( th /\ ps ) -> ( th /\ ch ) ) ) $= ( idd anim12d ) ADDBCADFEG $.
$}
${
anim12i.1 $e |- ( ph -> ps ) $.
anim12i.2 $e |- ( ch -> th ) $.
anim12i $p |- ( ( ph /\ ch ) -> ( ps /\ th ) ) $= ( wa id syl2an ) ABDBDGZCEFJHI $.
anim12ci $p |- ( ( ph /\ ch ) -> ( th /\ ps ) ) $= ( wa anim12i ancoms ) CADBGCDABFEHI $.
$}
${
anim1i.1 $e |- ( ph -> ps ) $.
anim1i $p |- ( ( ph /\ ch ) -> ( ps /\ ch ) ) $= ( id anim12i ) ABCCDCEF $.
anim1ci $p |- ( ( ph /\ ch ) -> ( ch /\ ps ) ) $= ( id anim12ci ) ABCCDCEF $.
anim2i $p |- ( ( ch /\ ph ) -> ( ch /\ ps ) ) $= ( id anim12i ) CCABCEDF $.
$}
${
anim12ii.1 $e |- ( ph -> ( ps -> ch ) ) $.
anim12ii.2 $e |- ( th -> ( ps -> ta ) ) $.
anim12ii $p |- ( ( ph /\ th ) -> ( ps -> ( ch /\ ta ) ) ) $= ( wi wa pm3.43 syl2an ) ABCHBEHBCEIHDFGBCEJK $.
$}
${
anim12dan.1 $e |- ( ( ph /\ ps ) -> ch ) $.
anim12dan.2 $e |- ( ( ph /\ th ) -> ta ) $.
anim12dan $p |- ( ( ph /\ ( ps /\ th ) ) -> ( ch /\ ta ) ) $= ( wa ex anim12d imp ) ABDHCEHABCDEABCFIADEGIJK $.
$}
${
im2an9.1 $e |- ( ph -> ( ps -> ch ) ) $.
im2an9.2 $e |- ( th -> ( ta -> et ) ) $.
im2anan9 $p |- ( ( ph /\ th ) -> ( ( ps /\ ta ) -> ( ch /\ et ) ) ) $= ( wa adantrd adantld anim12ii ) ABEICDFABCEGJDEFBHKL $.
im2anan9r $p |- ( ( th /\ ph ) -> ( ( ps /\ ta ) -> ( ch /\ et ) ) ) $= ( wa wi im2anan9 ancoms ) ADBEICFIJABCDEFGHKL $.
$}
pm3.45 $p |- ( ( ph -> ps ) -> ( ( ph /\ ch ) -> ( ps /\ ch ) ) ) $= ( wi id anim1d ) ABDZABCGEF $.
${
anbi.1 $e |- ( ph <-> ps ) $.
anbi2i $p |- ( ( ch /\ ph ) <-> ( ch /\ ps ) ) $= ( wb a1i pm5.32i ) CABABECDFG $.
anbi1i $p |- ( ( ph /\ ch ) <-> ( ps /\ ch ) ) $= ( wb a1i pm5.32ri ) CABABECDFG $.
anbi2ci $p |- ( ( ph /\ ch ) <-> ( ch /\ ps ) ) $= ( wa anbi1i biancomi ) ACECBABCDFG $.
anbi1ci $p |- ( ( ch /\ ph ) <-> ( ps /\ ch ) ) $= ( wa anbi2i biancomi ) CAEBCABCDFG $.
$}
${
bianbi.1 $e |- ( ph <-> ( ps /\ ch ) ) $.
bianbi.2 $e |- ( ps <-> th ) $.
bianbi $p |- ( ph <-> ( th /\ ch ) ) $= ( wa anbi1i bitri ) ABCGDCGEBDCFHI $.
$}
${
anbi12.1 $e |- ( ph <-> ps ) $.
anbi12.2 $e |- ( ch <-> th ) $.
anbi12i $p |- ( ( ph /\ ch ) <-> ( ps /\ th ) ) $= ( wa anbi2i bianbi ) ACGADBCDAFHEI $.
anbi12ci $p |- ( ( ph /\ ch ) <-> ( th /\ ps ) ) $= ( wa anbi12i biancomi ) ACGDBABCDEFHI $.
$}
${
anbid.1 $e |- ( ph -> ( ps <-> ch ) ) $.
anbi2d $p |- ( ph -> ( ( th /\ ps ) <-> ( th /\ ch ) ) ) $= ( wb a1d pm5.32d ) ADBCABCFDEGH $.
anbi1d $p |- ( ph -> ( ( ps /\ th ) <-> ( ch /\ th ) ) ) $= ( wb a1d pm5.32rd ) ADBCABCFDEGH $.
$}
${
anbi12d.1 $e |- ( ph -> ( ps <-> ch ) ) $.
anbi12d.2 $e |- ( ph -> ( th <-> ta ) ) $.
anbi12d $p |- ( ph -> ( ( ps /\ th ) <-> ( ch /\ ta ) ) ) $= ( wa anbi1d anbi2d bitrd ) ABDHCDHCEHABCDFIADECGJK $.
$}
anbi1 $p |- ( ( ph <-> ps ) -> ( ( ph /\ ch ) <-> ( ps /\ ch ) ) ) $= ( wb id anbi1d ) ABDZABCGEF $.
anbi2 $p |- ( ( ph <-> ps ) -> ( ( ch /\ ph ) <-> ( ch /\ ps ) ) ) $= ( wb id anbi2d ) ABDZABCGEF $.
${
anbi1cd.1 $e |- ( ph -> ( ps <-> ch ) ) $.
anbi1cd $p |- ( ph -> ( ( th /\ ps ) <-> ( ch /\ th ) ) ) $= ( wa anbi2d biancomd ) ADBFCDABCDEGH $.
$}
an2anr $p |- ( ( ( ph /\ ps ) /\ ( ch /\ th ) ) <-> ( ( ps /\ ph ) /\ ( th /\ ch ) ) ) $= ( wa ancom anbi12i ) ABEBAECDEDCEABFCDFG $.
pm4.38 $p |- ( ( ( ph <-> ch ) /\ ( ps <-> th ) ) -> ( ( ph /\ ps ) <-> ( ch /\ th ) ) ) $= ( wb wa simpl simpr anbi12d ) ACEZBDEZFACBDJKGJKHI $.
${
bi2an9.1 $e |- ( ph -> ( ps <-> ch ) ) $.
bi2an9.2 $e |- ( th -> ( ta <-> et ) ) $.
bi2anan9 $p |- ( ( ph /\ th ) -> ( ( ps /\ ta ) <-> ( ch /\ et ) ) ) $= ( wb wa pm4.38 syl2an ) ABCIEFIBEJCFJIDGHBECFKL $.
bi2anan9r $p |- ( ( th /\ ph ) -> ( ( ps /\ ta ) <-> ( ch /\ et ) ) ) $= ( wa wb bi2anan9 ancoms ) ADBEICFIJABCDEFGHKL $.
bi2bian9 $p |- ( ( ph /\ th ) -> ( ( ps <-> ta ) <-> ( ch <-> et ) ) ) $= ( wa wb adantr adantl bibi12d ) ADIBCEFABCJDGKDEFJAHLM $.
$}
${
anbiim.1 $e |- ( ph -> ( ch -> th ) ) $.
anbiim.2 $e |- ( ps -> ( th -> ch ) ) $.
anbiim $p |- ( ( ph /\ ps ) -> ( ch <-> th ) ) $= ( wb impbid21d impcom ) BACDGBACDEFHI $.
anbiimOLD $p |- ( ( ph /\ ps ) -> ( ch <-> th ) ) $= ( wa wi adantr adantl impbid ) ABGCDACDHBEIBDCHAFJK $.
$}
${
bianass.1 $e |- ( ph <-> ( ps /\ ch ) ) $.
bianass $p |- ( ( et /\ ph ) <-> ( ( et /\ ps ) /\ ch ) ) $= ( wa anbi2i anass bitr4i ) DAFDBCFZFDBFCFAJDEGDBCHI $.
bianassc $p |- ( ( et /\ ph ) <-> ( ( ps /\ et ) /\ ch ) ) $= ( wa bianass ancom bianbi ) DAFDBFCBDFABCDEGDBHI $.
$}
an21 $p |- ( ( ( ph /\ ps ) /\ ch ) <-> ( ps /\ ( ph /\ ch ) ) ) $= ( wa biid bianassc bicomi ) BACDZDABDCDHACBHEFG $.
an12 $p |- ( ( ph /\ ( ps /\ ch ) ) <-> ( ps /\ ( ph /\ ch ) ) ) $= ( wa ancom bianass biancomi ) ABCDZDBACDHCBABCEFG $.
an32 $p |- ( ( ( ph /\ ps ) /\ ch ) <-> ( ( ph /\ ch ) /\ ps ) ) $= ( wa an21 biancomi ) ABDCDACDBABCEF $.
an13 $p |- ( ( ph /\ ( ps /\ ch ) ) <-> ( ch /\ ( ps /\ ph ) ) ) $= ( wa an21 ancom bitr3i ) ABCDDBADZCDCHDBACEHCFG $.
an31 $p |- ( ( ( ph /\ ps ) /\ ch ) <-> ( ( ch /\ ps ) /\ ph ) ) $= ( wa an13 anass 3bitr4i ) ABCDDCBADDABDCDCBDADABCEABCFCBAFG $.
${
an12s.1 $e |- ( ( ph /\ ( ps /\ ch ) ) -> th ) $.
an12s $p |- ( ( ps /\ ( ph /\ ch ) ) -> th ) $= ( wa an12 sylbi ) BACFFABCFFDBACGEH $.
ancom2s $p |- ( ( ph /\ ( ch /\ ps ) ) -> th ) $= ( wa pm3.22 sylan2 ) CBFABCFDCBGEH $.
an13s $p |- ( ( ch /\ ( ps /\ ph ) ) -> th ) $= ( exp32 com13 imp32 ) CBADABCDABCDEFGH $.
$}
${
an32s.1 $e |- ( ( ( ph /\ ps ) /\ ch ) -> th ) $.
an32s $p |- ( ( ( ph /\ ch ) /\ ps ) -> th ) $= ( wa an32 sylbi ) ACFBFABFCFDACBGEH $.
ancom1s $p |- ( ( ( ps /\ ph ) /\ ch ) -> th ) $= ( wa pm3.22 sylan ) BAFABFCDBAGEH $.
an31s $p |- ( ( ( ch /\ ps ) /\ ph ) -> th ) $= ( exp31 com13 imp31 ) CBADABCDABCDEFGH $.
$}
${
anass1rs.1 $e |- ( ( ph /\ ( ps /\ ch ) ) -> th ) $.
anass1rs $p |- ( ( ( ph /\ ch ) /\ ps ) -> th ) $= ( anassrs an32s ) ABCDABCDEFG $.
$}
an4 $p |- ( ( ( ph /\ ps ) /\ ( ch /\ th ) ) <-> ( ( ph /\ ch ) /\ ( ps /\ th ) ) ) $= ( wa anass an12 bianass bitri ) ABECDEZEABJEZEACEBDEZEABJFKCLABCDGHI $.
an42 $p |- ( ( ( ph /\ ps ) /\ ( ch /\ th ) ) <-> ( ( ph /\ ch ) /\ ( th /\ ps ) ) ) $= ( wa an4 ancom anbi2i bitri ) ABECDEEACEZBDEZEJDBEZEABCDFKLJBDGHI $.
an43 $p |- ( ( ( ph /\ ps ) /\ ( ch /\ th ) ) <-> ( ( ph /\ th ) /\ ( ps /\ ch ) ) ) $= ( wa an42 bicomi ) ADEBCEEABECDEEADBCFG $.
an3 $p |- ( ( ( ph /\ ps ) /\ ( ch /\ th ) ) -> ( ph /\ th ) ) $= ( wa an43 simplbi ) ABECDEEADEBCEABCDFG $.
${
an4s.1 $e |- ( ( ( ph /\ ps ) /\ ( ch /\ th ) ) -> ta ) $.
an4s $p |- ( ( ( ph /\ ch ) /\ ( ps /\ th ) ) -> ta ) $= ( wa an4 sylbi ) ACGBDGGABGCDGGEACBDHFI $.
$}
${
an41r3s.1 $e |- ( ( ( ph /\ ps ) /\ ( ch /\ th ) ) -> ta ) $.
an42s $p |- ( ( ( ph /\ ch ) /\ ( th /\ ps ) ) -> ta ) $= ( wa an4s ancom2s ) ACGBDEABCDEFHI $.
$}
anabs1 $p |- ( ( ( ph /\ ps ) /\ ph ) <-> ( ph /\ ps ) ) $= ( wa simpl pm4.71i bicomi ) ABCZGACGAABDEF $.
anabs5 $p |- ( ( ph /\ ( ph /\ ps ) ) <-> ( ph /\ ps ) ) $= ( wa ibar bicomd pm5.32i ) AABCZBABGABDEF $.
anabs7 $p |- ( ( ps /\ ( ph /\ ps ) ) <-> ( ph /\ ps ) ) $= ( wa simpr pm4.71ri bicomi ) ABCZBGCGBABDEF $.
${
anabsan.1 $e |- ( ( ( ph /\ ph ) /\ ps ) -> ch ) $.
anabsan $p |- ( ( ph /\ ps ) -> ch ) $= ( wa pm4.24 sylanb ) AAAEBCAFDG $.
$}
${
anabss1.1 $e |- ( ( ( ph /\ ps ) /\ ph ) -> ch ) $.
anabss1 $p |- ( ( ph /\ ps ) -> ch ) $= ( an32s anabsan ) ABCABACDEF $.
$}
${
anabss4.1 $e |- ( ( ( ps /\ ph ) /\ ps ) -> ch ) $.
anabss4 $p |- ( ( ph /\ ps ) -> ch ) $= ( anabss1 ancoms ) BACBACDEF $.
$}
${
anabss5.1 $e |- ( ( ph /\ ( ph /\ ps ) ) -> ch ) $.
anabss5 $p |- ( ( ph /\ ps ) -> ch ) $= ( anassrs anabsan ) ABCAABCDEF $.
$}
${
anabsi5.1 $e |- ( ph -> ( ( ph /\ ps ) -> ch ) ) $.
anabsi5 $p |- ( ( ph /\ ps ) -> ch ) $= ( wa simpl mpcom ) AABECABFDG $.
$}
${
anabsi6.1 $e |- ( ph -> ( ( ps /\ ph ) -> ch ) ) $.
anabsi6 $p |- ( ( ph /\ ps ) -> ch ) $= ( ancomsd anabsi5 ) ABCABACDEF $.
$}
${
anabsi7.1 $e |- ( ps -> ( ( ph /\ ps ) -> ch ) ) $.
anabsi7 $p |- ( ( ph /\ ps ) -> ch ) $= ( anabsi6 ancoms ) BACBACDEF $.
$}
${
anabsi8.1 $e |- ( ps -> ( ( ps /\ ph ) -> ch ) ) $.
anabsi8 $p |- ( ( ph /\ ps ) -> ch ) $= ( anabsi5 ancoms ) BACBACDEF $.
$}
${
anabss7.1 $e |- ( ( ps /\ ( ph /\ ps ) ) -> ch ) $.
anabss7 $p |- ( ( ph /\ ps ) -> ch ) $= ( anassrs anabss4 ) ABCBABCDEF $.
$}
${
anabsan2.1 $e |- ( ( ph /\ ( ps /\ ps ) ) -> ch ) $.
anabsan2 $p |- ( ( ph /\ ps ) -> ch ) $= ( an12s anabss7 ) ABCABBCDEF $.
$}
${
anabss3.1 $e |- ( ( ( ph /\ ps ) /\ ps ) -> ch ) $.
anabss3 $p |- ( ( ph /\ ps ) -> ch ) $= ( anasss anabsan2 ) ABCABBCDEF $.
$}
anandi $p |- ( ( ph /\ ( ps /\ ch ) ) <-> ( ( ph /\ ps ) /\ ( ph /\ ch ) ) ) $= ( wa anidm anbi1i an4 bitr3i ) ABCDZDAADZIDABDACDDJAIAEFAABCGH $.
anandir $p |- ( ( ( ph /\ ps ) /\ ch ) <-> ( ( ph /\ ch ) /\ ( ps /\ ch ) ) ) $= ( wa anidm anbi2i an4 bitr3i ) ABDZCDICCDZDACDBCDDJCICEFABCCGH $.
${
anandis.1 $e |- ( ( ( ph /\ ps ) /\ ( ph /\ ch ) ) -> ta ) $.
anandis $p |- ( ( ph /\ ( ps /\ ch ) ) -> ta ) $= ( wa an4s anabsan ) ABCFDABACDEGH $.
$}
${
anandirs.1 $e |- ( ( ( ph /\ ch ) /\ ( ps /\ ch ) ) -> ta ) $.
anandirs $p |- ( ( ( ph /\ ps ) /\ ch ) -> ta ) $= ( wa an4s anabsan2 ) ABFCDACBCDEGH $.
$}
${
sylanl1.1 $e |- ( ph -> ps ) $.
sylanl1.2 $e |- ( ( ( ps /\ ch ) /\ th ) -> ta ) $.
sylanl1 $p |- ( ( ( ph /\ ch ) /\ th ) -> ta ) $= ( wa anim1i sylan ) ACHBCHDEABCFIGJ $.
$}
${
sylanl2.1 $e |- ( ph -> ch ) $.
sylanl2.2 $e |- ( ( ( ps /\ ch ) /\ th ) -> ta ) $.
sylanl2 $p |- ( ( ( ps /\ ph ) /\ th ) -> ta ) $= ( adantl syldanl ) BACDEACBFHGI $.
$}
${
sylanr1.1 $e |- ( ph -> ch ) $.
sylanr1.2 $e |- ( ( ps /\ ( ch /\ th ) ) -> ta ) $.
sylanr1 $p |- ( ( ps /\ ( ph /\ th ) ) -> ta ) $= ( wa anim1i sylan2 ) ADHBCDHEACDFIGJ $.
$}
${
sylanr2.1 $e |- ( ph -> th ) $.
sylanr2.2 $e |- ( ( ps /\ ( ch /\ th ) ) -> ta ) $.
sylanr2 $p |- ( ( ps /\ ( ch /\ ph ) ) -> ta ) $= ( wa anim2i sylan2 ) CAHBCDHEADCFIGJ $.
$}
${
syl6an.1 $e |- ( ph -> ps ) $.
syl6an.2 $e |- ( ph -> ( ch -> th ) ) $.
syl6an.3 $e |- ( ( ps /\ th ) -> ta ) $.
syl6an $p |- ( ph -> ( ch -> ta ) ) $= ( ex sylsyld ) ABCDEFGBDEHIJ $.
$}
${
syl2an2r.1 $e |- ( ph -> ps ) $.
syl2an2r.2 $e |- ( ( ph /\ ch ) -> th ) $.
syl2an2r.3 $e |- ( ( ps /\ th ) -> ta ) $.
syl2an2r $p |- ( ( ph /\ ch ) -> ta ) $= ( sylan syldan ) ACDEGABDEFHIJ $.
$}
${
syl2an2.1 $e |- ( ph -> ps ) $.
syl2an2.2 $e |- ( ( ch /\ ph ) -> th ) $.
syl2an2.3 $e |- ( ( ps /\ th ) -> ta ) $.
syl2an2 $p |- ( ( ch /\ ph ) -> ta ) $= ( wa adantl syl2anc ) CAIBDEABCFJGHK $.
$}
${
mpdan.1 $e |- ( ph -> ps ) $.
mpdan.2 $e |- ( ( ph /\ ps ) -> ch ) $.
mpdan $p |- ( ph -> ch ) $= ( id syl2anc ) AABCAFDEG $.
$}
${
mpancom.1 $e |- ( ps -> ph ) $.
mpancom.2 $e |- ( ( ph /\ ps ) -> ch ) $.
mpancom $p |- ( ps -> ch ) $= ( id syl2anc ) BABCDBFEG $.
$}
${
mpidan.1 $e |- ( ph -> ch ) $.
mpidan.2 $e |- ( ( ( ph /\ ps ) /\ ch ) -> th ) $.
mpidan $p |- ( ( ph /\ ps ) -> th ) $= ( wa adantr mpdan ) ABGCDACBEHFI $.
$}
${
mpan.1 $e |- ph $.
mpan.2 $e |- ( ( ph /\ ps ) -> ch ) $.
mpan $p |- ( ps -> ch ) $= ( a1i mpancom ) ABCABDFEG $.
$}
${
mpan2.1 $e |- ps $.
mpan2.2 $e |- ( ( ph /\ ps ) -> ch ) $.
mpan2 $p |- ( ph -> ch ) $= ( a1i mpdan ) ABCBADFEG $.
$}
${
mp2an.1 $e |- ph $.
mp2an.2 $e |- ps $.
mp2an.3 $e |- ( ( ph /\ ps ) -> ch ) $.
mp2an $p |- ch $= ( mpan ax-mp ) BCEABCDFGH $.
$}
${
mp4an.1 $e |- ph $.
mp4an.2 $e |- ps $.
mp4an.3 $e |- ch $.
mp4an.4 $e |- th $.
mp4an.5 $e |- ( ( ( ph /\ ps ) /\ ( ch /\ th ) ) -> ta ) $.
mp4an $p |- ta $= ( wa pm3.2i mp2an ) ABKCDKEABFGLCDHILJM $.
$}
${
mpan2d.1 $e |- ( ph -> ch ) $.
mpan2d.2 $e |- ( ph -> ( ( ps /\ ch ) -> th ) ) $.
mpan2d $p |- ( ph -> ( ps -> th ) ) $= ( expd mpid ) ABCDEABCDFGH $.
$}
${
mpand.1 $e |- ( ph -> ps ) $.
mpand.2 $e |- ( ph -> ( ( ps /\ ch ) -> th ) ) $.
mpand $p |- ( ph -> ( ch -> th ) ) $= ( ancomsd mpan2d ) ACBDEABCDFGH $.
$}
${
mpani.1 $e |- ps $.
mpani.2 $e |- ( ph -> ( ( ps /\ ch ) -> th ) ) $.
mpani $p |- ( ph -> ( ch -> th ) ) $= ( a1i mpand ) ABCDBAEGFH $.
$}
${
mpan2i.1 $e |- ch $.
mpan2i.2 $e |- ( ph -> ( ( ps /\ ch ) -> th ) ) $.
mpan2i $p |- ( ph -> ( ps -> th ) ) $= ( a1i mpan2d ) ABCDCAEGFH $.
$}
${
mp2ani.1 $e |- ps $.
mp2ani.2 $e |- ch $.
mp2ani.3 $e |- ( ph -> ( ( ps /\ ch ) -> th ) ) $.
mp2ani $p |- ( ph -> th ) $= ( mpani mpi ) ACDFABCDEGHI $.
$}
${
mp2and.1 $e |- ( ph -> ps ) $.
mp2and.2 $e |- ( ph -> ch ) $.
mp2and.3 $e |- ( ph -> ( ( ps /\ ch ) -> th ) ) $.
mp2and $p |- ( ph -> th ) $= ( mpand mpd ) ACDFABCDEGHI $.
$}
${
mpanl1.1 $e |- ph $.
mpanl1.2 $e |- ( ( ( ph /\ ps ) /\ ch ) -> th ) $.
mpanl1 $p |- ( ( ps /\ ch ) -> th ) $= ( wa jctl sylan ) BABGCDBAEHFI $.
$}
${
mpanl2.1 $e |- ps $.
mpanl2.2 $e |- ( ( ( ph /\ ps ) /\ ch ) -> th ) $.
mpanl2 $p |- ( ( ph /\ ch ) -> th ) $= ( wa jctr sylan ) AABGCDABEHFI $.
$}
${
mpanl12.1 $e |- ph $.
mpanl12.2 $e |- ps $.
mpanl12.3 $e |- ( ( ( ph /\ ps ) /\ ch ) -> th ) $.
mpanl12 $p |- ( ch -> th ) $= ( mpanl1 mpan ) BCDFABCDEGHI $.
$}
${
mpanr1.1 $e |- ps $.
mpanr1.2 $e |- ( ( ph /\ ( ps /\ ch ) ) -> th ) $.
mpanr1 $p |- ( ( ph /\ ch ) -> th ) $= ( anassrs mpanl2 ) ABCDEABCDFGH $.
$}
${
mpanr2.1 $e |- ch $.
mpanr2.2 $e |- ( ( ph /\ ( ps /\ ch ) ) -> th ) $.
mpanr2 $p |- ( ( ph /\ ps ) -> th ) $= ( wa jctr sylan2 ) BABCGDBCEHFI $.
$}
${
mpanr12.1 $e |- ps $.
mpanr12.2 $e |- ch $.
mpanr12.3 $e |- ( ( ph /\ ( ps /\ ch ) ) -> th ) $.
mpanr12 $p |- ( ph -> th ) $= ( mpanr1 mpan2 ) ACDFABCDEGHI $.
$}
${
mpanlr1.1 $e |- ps $.
mpanlr1.2 $e |- ( ( ( ph /\ ( ps /\ ch ) ) /\ th ) -> ta ) $.
mpanlr1 $p |- ( ( ( ph /\ ch ) /\ th ) -> ta ) $= ( wa jctl sylanl2 ) CABCHDECBFIGJ $.
$}
${
mpbirand.1 $e |- ( ph -> ch ) $.
mpbirand.2 $e |- ( ph -> ( ps <-> ( ch /\ th ) ) ) $.
mpbirand $p |- ( ph -> ( ps <-> th ) ) $= ( wa biantrurd bitr4d ) ABCDGDFACDEHI $.
$}
${
mpbiran2d.1 $e |- ( ph -> th ) $.
mpbiran2d.2 $e |- ( ph -> ( ps <-> ( ch /\ th ) ) ) $.
mpbiran2d $p |- ( ph -> ( ps <-> ch ) ) $= ( biancomd mpbirand ) ABDCEABDCFGH $.
$}
${
mpbiran.1 $e |- ps $.
mpbiran.2 $e |- ( ph <-> ( ps /\ ch ) ) $.
mpbiran $p |- ( ph <-> ch ) $= ( wa biantrur bitr4i ) ABCFCEBCDGH $.
$}
${
mpbiran2.1 $e |- ch $.
mpbiran2.2 $e |- ( ph <-> ( ps /\ ch ) ) $.
mpbiran2 $p |- ( ph <-> ps ) $= ( biancomi mpbiran ) ACBDACBEFG $.
$}
${
mpbir2an.1 $e |- ps $.
mpbir2an.2 $e |- ch $.
mpbir2an.maj $e |- ( ph <-> ( ps /\ ch ) ) $.
mpbir2an $p |- ph $= ( mpbiran mpbir ) ACEABCDFGH $.
$}
${
mpbi2and.1 $e |- ( ph -> ps ) $.
mpbi2and.2 $e |- ( ph -> ch ) $.
mpbi2and.3 $e |- ( ph -> ( ( ps /\ ch ) <-> th ) ) $.
mpbi2and $p |- ( ph -> th ) $= ( wa jca mpbid ) ABCHDABCEFIGJ $.
$}
${
mpbir2and.1 $e |- ( ph -> ch ) $.
mpbir2and.2 $e |- ( ph -> th ) $.
mpbir2and.3 $e |- ( ph -> ( ps <-> ( ch /\ th ) ) ) $.
mpbir2and $p |- ( ph -> ps ) $= ( wa jca mpbird ) ABCDHACDEFIGJ $.
$}
${
adant2.1 $e |- ( ( ph /\ ps ) -> ch ) $.
adantll $p |- ( ( ( th /\ ph ) /\ ps ) -> ch ) $= ( wa simpr sylan ) DAFABCDAGEH $.
adantlr $p |- ( ( ( ph /\ th ) /\ ps ) -> ch ) $= ( wa simpl sylan ) ADFABCADGEH $.
adantrl $p |- ( ( ph /\ ( th /\ ps ) ) -> ch ) $= ( wa simpr sylan2 ) DBFABCDBGEH $.
adantrr $p |- ( ( ph /\ ( ps /\ th ) ) -> ch ) $= ( wa simpl sylan2 ) BDFABCBDGEH $.
$}
${
adantl2.1 $e |- ( ( ( ph /\ ps ) /\ ch ) -> th ) $.
adantlll $p |- ( ( ( ( ta /\ ph ) /\ ps ) /\ ch ) -> th ) $= ( wa simpr sylanl1 ) EAGABCDEAHFI $.
adantllr $p |- ( ( ( ( ph /\ ta ) /\ ps ) /\ ch ) -> th ) $= ( wa simpl sylanl1 ) AEGABCDAEHFI $.
adantlrl $p |- ( ( ( ph /\ ( ta /\ ps ) ) /\ ch ) -> th ) $= ( wa simpr sylanl2 ) EBGABCDEBHFI $.
adantlrr $p |- ( ( ( ph /\ ( ps /\ ta ) ) /\ ch ) -> th ) $= ( wa simpl sylanl2 ) BEGABCDBEHFI $.
$}
${
adantr2.1 $e |- ( ( ph /\ ( ps /\ ch ) ) -> th ) $.
adantrll $p |- ( ( ph /\ ( ( ta /\ ps ) /\ ch ) ) -> th ) $= ( wa simpr sylanr1 ) EBGABCDEBHFI $.
adantrlr $p |- ( ( ph /\ ( ( ps /\ ta ) /\ ch ) ) -> th ) $= ( wa simpl sylanr1 ) BEGABCDBEHFI $.
adantrrl $p |- ( ( ph /\ ( ps /\ ( ta /\ ch ) ) ) -> th ) $= ( wa simpr sylanr2 ) ECGABCDECHFI $.
adantrrr $p |- ( ( ph /\ ( ps /\ ( ch /\ ta ) ) ) -> th ) $= ( wa simpl sylanr2 ) CEGABCDCEHFI $.
$}
${
ad2ant.1 $e |- ( ph -> ps ) $.
ad2antrr $p |- ( ( ( ph /\ ch ) /\ th ) -> ps ) $= ( adantr adantlr ) ADBCABDEFG $.
ad2antlr $p |- ( ( ( ch /\ ph ) /\ th ) -> ps ) $= ( adantr adantll ) ADBCABDEFG $.
ad2antrl $p |- ( ( ch /\ ( ph /\ th ) ) -> ps ) $= ( adantl adantrr ) CABDABCEFG $.
ad2antll $p |- ( ( ch /\ ( th /\ ph ) ) -> ps ) $= ( wa adantl ) DAFBCABDEGG $.
ad3antrrr $p |- ( ( ( ( ph /\ ch ) /\ th ) /\ ta ) -> ps ) $= ( wa adantr ad2antrr ) ACGBDEABCFHI $.
ad3antlr $p |- ( ( ( ( ch /\ ph ) /\ th ) /\ ta ) -> ps ) $= ( wa adantl ad2antrr ) CAGBDEABCFHI $.
ad4antr $p |- ( ( ( ( ( ph /\ ch ) /\ th ) /\ ta ) /\ et ) -> ps ) $= ( wa adantr ad3antrrr ) ACHBDEFABCGIJ $.
ad4antlr $p |- ( ( ( ( ( ch /\ ph ) /\ th ) /\ ta ) /\ et ) -> ps ) $= ( wa adantl ad3antrrr ) CAHBDEFABCGIJ $.
ad5antr $p |- ( ( ( ( ( ( ph /\ ch ) /\ th ) /\ ta ) /\ et ) /\ ze ) -> ps ) $= ( wa adantr ad4antr ) ACIBDEFGABCHJK $.
ad5antlr $p |- ( ( ( ( ( ( ch /\ ph ) /\ th ) /\ ta ) /\ et ) /\ ze ) -> ps ) $= ( wa adantl ad4antr ) CAIBDEFGABCHJK $.
ad6antr $p |- ( ( ( ( ( ( ( ph /\ ch ) /\ th ) /\ ta ) /\ et ) /\ ze ) /\ si ) -> ps ) $= ( wa adantr ad5antr ) ACJBDEFGHABCIKL $.
ad6antlr $p |- ( ( ( ( ( ( ( ch /\ ph ) /\ th ) /\ ta ) /\ et ) /\ ze ) /\ si ) -> ps ) $= ( wa adantl ad5antr ) CAJBDEFGHABCIKL $.
ad7antr $p |- ( ( ( ( ( ( ( ( ph /\ ch ) /\ th ) /\ ta ) /\ et ) /\ ze ) /\ si ) /\ rh ) -> ps ) $= ( wa adantr ad6antr ) ACKBDEFGHIABCJLM $.
ad7antlr $p |- ( ( ( ( ( ( ( ( ch /\ ph ) /\ th ) /\ ta ) /\ et ) /\ ze ) /\ si ) /\ rh ) -> ps ) $= ( wa adantl ad6antr ) CAKBDEFGHIABCJLM $.
ad8antr $p |- ( ( ( ( ( ( ( ( ( ph /\ ch ) /\ th ) /\ ta ) /\ et ) /\ ze ) /\ si ) /\ rh ) /\ mu ) -> ps ) $= ( wa adantr ad7antr ) ACLBDEFGHIJABCKMN $.
ad8antlr $p |- ( ( ( ( ( ( ( ( ( ch /\ ph ) /\ th ) /\ ta ) /\ et ) /\ ze ) /\ si ) /\ rh ) /\ mu ) -> ps ) $= ( wa adantl ad7antr ) CALBDEFGHIJABCKMN $.
ad9antr $p |- ( ( ( ( ( ( ( ( ( ( ph /\ ch ) /\ th ) /\ ta ) /\ et ) /\ ze ) /\ si ) /\ rh ) /\ mu ) /\ la ) -> ps ) $= ( wa adantr ad8antr ) ACMBDEFGHIJKABCLNO $.
ad9antlr $p |- ( ( ( ( ( ( ( ( ( ( ch /\ ph ) /\ th ) /\ ta ) /\ et ) /\ ze ) /\ si ) /\ rh ) /\ mu ) /\ la ) -> ps ) $= ( wa adantl ad8antr ) CAMBDEFGHIJKABCLNO $.
ad10antr $p |- ( ( ( ( ( ( ( ( ( ( ( ph /\ ch ) /\ th ) /\ ta ) /\ et ) /\ ze ) /\ si ) /\ rh ) /\ mu ) /\ la ) /\ ka ) -> ps ) $= ( wa adantr ad9antr ) ACNBDEFGHIJKLABCMOP $.
ad10antlr $p |- ( ( ( ( ( ( ( ( ( ( ( ch /\ ph ) /\ th ) /\ ta ) /\ et ) /\ ze ) /\ si ) /\ rh ) /\ mu ) /\ la ) /\ ka ) -> ps ) $= ( wa adantl ad9antr ) CANBDEFGHIJKLABCMOP $.
$}
${
ad2ant2.1 $e |- ( ( ph /\ ps ) -> ch ) $.
ad2ant2l $p |- ( ( ( th /\ ph ) /\ ( ta /\ ps ) ) -> ch ) $= ( wa adantrl adantll ) AEBGCDABCEFHI $.
ad2ant2r $p |- ( ( ( ph /\ th ) /\ ( ps /\ ta ) ) -> ch ) $= ( wa adantrr adantlr ) ABEGCDABCEFHI $.
ad2ant2lr $p |- ( ( ( th /\ ph ) /\ ( ps /\ ta ) ) -> ch ) $= ( wa adantrr adantll ) ABEGCDABCEFHI $.
ad2ant2rl $p |- ( ( ( ph /\ th ) /\ ( ta /\ ps ) ) -> ch ) $= ( wa adantrl adantlr ) AEBGCDABCEFHI $.
$}
${
adantl3r.1 $e |- ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) -> ta ) $.
adantl3r $p |- ( ( ( ( ( ph /\ et ) /\ ps ) /\ ch ) /\ th ) -> ta ) $= ( wa id adantlr sylanl1 ) AFHBHABHZCDEABLFLIJGK $.
$}
${
ad4ant2.1 $e |- ( ( ph /\ ps ) -> ch ) $.
ad4ant13 $p |- ( ( ( ( ph /\ th ) /\ ps ) /\ ta ) -> ch ) $= ( wa adantr adantllr ) ABECDABGCEFHI $.
ad4ant14 $p |- ( ( ( ( ph /\ th ) /\ ta ) /\ ps ) -> ch ) $= ( wa adantlr ) ADGBCEABCDFHH $.
ad4ant23 $p |- ( ( ( ( th /\ ph ) /\ ps ) /\ ta ) -> ch ) $= ( wa adantr adantlll ) ABECDABGCEFHI $.
ad4ant24 $p |- ( ( ( ( th /\ ph ) /\ ta ) /\ ps ) -> ch ) $= ( adantlr adantlll ) AEBCDABCEFGH $.
$}
${
adantl4r.1 $e |- ( ( ( ( ( ph /\ si ) /\ rh ) /\ mu ) /\ la ) -> ka ) $.
adantl4r $p |- ( ( ( ( ( ( ph /\ ze ) /\ si ) /\ rh ) /\ mu ) /\ la ) -> ka ) $= ( wa wi ex adantl3r imp ) ABICIDIEIFGACDEFGJBACIDIEIFGHKLM $.
$}
${
ad5ant2.1 $e |- ( ( ph /\ ps ) -> ch ) $.
ad5ant13 $p |- ( ( ( ( ( ph /\ th ) /\ ps ) /\ ta ) /\ et ) -> ch ) $= ( wa adantlr ad2antrr ) ADHBHCEFABCDGIJ $.
ad5ant14 $p |- ( ( ( ( ( ph /\ th ) /\ ta ) /\ ps ) /\ et ) -> ch ) $= ( wa adantlr ad4ant13 ) ADHBCEFABCDGIJ $.
ad5ant15 $p |- ( ( ( ( ( ph /\ th ) /\ ta ) /\ et ) /\ ps ) -> ch ) $= ( wa adantlr ad4ant14 ) ADHBCEFABCDGIJ $.
ad5ant23 $p |- ( ( ( ( ( th /\ ph ) /\ ps ) /\ ta ) /\ et ) -> ch ) $= ( wa adantll ad2antrr ) DAHBHCEFABCDGIJ $.
ad5ant24 $p |- ( ( ( ( ( th /\ ph ) /\ ta ) /\ ps ) /\ et ) -> ch ) $= ( wa adantll ad4ant13 ) DAHBCEFABCDGIJ $.
ad5ant25 $p |- ( ( ( ( ( th /\ ph ) /\ ta ) /\ et ) /\ ps ) -> ch ) $= ( wa adantll ad4ant14 ) DAHBCEFABCDGIJ $.
$}
${
adantl5r.1 $e |- ( ( ( ( ( ( ph /\ ze ) /\ si ) /\ rh ) /\ mu ) /\ la ) -> ka ) $.
adantl5r $p |- ( ( ( ( ( ( ( ph /\ et ) /\ ze ) /\ si ) /\ rh ) /\ mu ) /\ la ) -> ka ) $= ( wa wi ex adantl4r imp ) ABJCJDJEJFJGHABCDEFGHKACJDJEJFJGHILMN $.
$}
${
adantl6r.1 $e |- ( ( ( ( ( ( ( ph /\ et ) /\ ze ) /\ si ) /\ rh ) /\ mu ) /\ la ) -> ka ) $.
adantl6r $p |- ( ( ( ( ( ( ( ( ph /\ ta ) /\ et ) /\ ze ) /\ si ) /\ rh ) /\ mu ) /\ la ) -> ka ) $= ( wa wi ex adantl5r imp ) ABKCKDKEKFKGKHIABCDEFGHILACKDKEKFKGKHIJMNO $.
$}
pm3.33 $p |- ( ( ( ph -> ps ) /\ ( ps -> ch ) ) -> ( ph -> ch ) ) $= ( wi imim1 imp ) ABDBCDACDABCEF $.
pm3.34 $p |- ( ( ( ps -> ch ) /\ ( ph -> ps ) ) -> ( ph -> ch ) ) $= ( wi imim2 imp ) BCDABDACDBCAEF $.
simpll $p |- ( ( ( ph /\ ps ) /\ ch ) -> ph ) $= ( id ad2antrr ) AABCADE $.
${
simplld.1 $e |- ( ph -> ( ( ps /\ ch ) /\ th ) ) $.
simplld $p |- ( ph -> ps ) $= ( wa simpld ) ABCABCFDEGG $.
$}
simplr $p |- ( ( ( ph /\ ps ) /\ ch ) -> ps ) $= ( id ad2antlr ) BBACBDE $.
${
simplrd.1 $e |- ( ph -> ( ( ps /\ ch ) /\ th ) ) $.
simplrd $p |- ( ph -> ch ) $= ( wa simpld simprd ) ABCABCFDEGH $.
$}
simprl $p |- ( ( ph /\ ( ps /\ ch ) ) -> ps ) $= ( id ad2antrl ) BBACBDE $.
${
simprld.1 $e |- ( ph -> ( ps /\ ( ch /\ th ) ) ) $.
simprld $p |- ( ph -> ch ) $= ( wa simprd simpld ) ACDABCDFEGH $.
$}
simprr $p |- ( ( ph /\ ( ps /\ ch ) ) -> ch ) $= ( id ad2antll ) CCABCDE $.
${
simprrd.1 $e |- ( ph -> ( ps /\ ( ch /\ th ) ) ) $.
simprrd $p |- ( ph -> th ) $= ( wa simprd ) ACDABCDFEGG $.
$}
simplll $p |- ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) -> ph ) $= ( id ad3antrrr ) AABCDAEF $.
simpllr $p |- ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) -> ps ) $= ( id ad3antlr ) BBACDBEF $.
simplrl $p |- ( ( ( ph /\ ( ps /\ ch ) ) /\ th ) -> ps ) $= ( wa simpl ad2antlr ) BCEBADBCFG $.
simplrr $p |- ( ( ( ph /\ ( ps /\ ch ) ) /\ th ) -> ch ) $= ( wa simpr ad2antlr ) BCECADBCFG $.
simprll $p |- ( ( ph /\ ( ( ps /\ ch ) /\ th ) ) -> ps ) $= ( wa simpl ad2antrl ) BCEBADBCFG $.
simprlr $p |- ( ( ph /\ ( ( ps /\ ch ) /\ th ) ) -> ch ) $= ( wa simpr ad2antrl ) BCECADBCFG $.
simprrl $p |- ( ( ph /\ ( ps /\ ( ch /\ th ) ) ) -> ch ) $= ( wa simpl ad2antll ) CDECABCDFG $.
simprrr $p |- ( ( ph /\ ( ps /\ ( ch /\ th ) ) ) -> th ) $= ( wa simpr ad2antll ) CDEDABCDFG $.
simp-4l $p |- ( ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) /\ ta ) -> ph ) $= ( id ad4antr ) AABCDEAFG $.
simp-4r $p |- ( ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) /\ ta ) -> ps ) $= ( id ad4antlr ) BBACDEBFG $.
simp-5l $p |- ( ( ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) /\ ta ) /\ et ) -> ph ) $= ( id ad5antr ) AABCDEFAGH $.
simp-5r $p |- ( ( ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) /\ ta ) /\ et ) -> ps ) $= ( id ad5antlr ) BBACDEFBGH $.
simp-6l $p |- ( ( ( ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) /\ ta ) /\ et ) /\ ze ) -> ph ) $= ( id ad6antr ) AABCDEFGAHI $.
simp-6r $p |- ( ( ( ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) /\ ta ) /\ et ) /\ ze ) -> ps ) $= ( id ad6antlr ) BBACDEFGBHI $.
simp-7l $p |- ( ( ( ( ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) /\ ta ) /\ et ) /\ ze ) /\ si ) -> ph ) $= ( id ad7antr ) AABCDEFGHAIJ $.
simp-7r $p |- ( ( ( ( ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) /\ ta ) /\ et ) /\ ze ) /\ si ) -> ps ) $= ( id ad7antlr ) BBACDEFGHBIJ $.
simp-8l $p |- ( ( ( ( ( ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) /\ ta ) /\ et ) /\ ze ) /\ si ) /\ rh ) -> ph ) $= ( id ad8antr ) AABCDEFGHIAJK $.
simp-8r $p |- ( ( ( ( ( ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) /\ ta ) /\ et ) /\ ze ) /\ si ) /\ rh ) -> ps ) $= ( id ad8antlr ) BBACDEFGHIBJK $.
simp-9l $p |- ( ( ( ( ( ( ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) /\ ta ) /\ et ) /\ ze ) /\ si ) /\ rh ) /\ mu ) -> ph ) $= ( id ad9antr ) AABCDEFGHIJAKL $.
simp-9r $p |- ( ( ( ( ( ( ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) /\ ta ) /\ et ) /\ ze ) /\ si ) /\ rh ) /\ mu ) -> ps ) $= ( id ad9antlr ) BBACDEFGHIJBKL $.
simp-10l $p |- ( ( ( ( ( ( ( ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) /\ ta ) /\ et ) /\ ze ) /\ si ) /\ rh ) /\ mu ) /\ la ) -> ph ) $= ( id ad10antr ) AABCDEFGHIJKALM $.
simp-10r $p |- ( ( ( ( ( ( ( ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) /\ ta ) /\ et ) /\ ze ) /\ si ) /\ rh ) /\ mu ) /\ la ) -> ps ) $= ( id ad10antlr ) BBACDEFGHIJKBLM $.
simp-11l $p |- ( ( ( ( ( ( ( ( ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) /\ ta ) /\ et ) /\ ze ) /\ si ) /\ rh ) /\ mu ) /\ la ) /\ ka ) -> ph ) $= ( wa simpl ad10antr ) ABMACDEFGHIJKLABNO $.
simp-11r $p |- ( ( ( ( ( ( ( ( ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) /\ ta ) /\ et ) /\ ze ) /\ si ) /\ rh ) /\ mu ) /\ la ) /\ ka ) -> ps ) $= ( wa simpr ad10antr ) ABMBCDEFGHIJKLABNO $.
${
pm2.01da.1 $e |- ( ( ph /\ ps ) -> -. ps ) $.
pm2.01da $p |- ( ph -> -. ps ) $= ( wn ex pm2.01d ) ABABBDCEF $.
$}
${
pm2.18da.1 $e |- ( ( ph /\ -. ps ) -> ps ) $.
pm2.18da $p |- ( ph -> ps ) $= ( wn ex pm2.18d ) ABABDBCEF $.
$}
${
impbida.1 $e |- ( ( ph /\ ps ) -> ch ) $.
impbida.2 $e |- ( ( ph /\ ch ) -> ps ) $.
impbida $p |- ( ph -> ( ps <-> ch ) ) $= ( ex impbid ) ABCABCDFACBEFG $.
$}
${
pm5.21nd.1 $e |- ( ( ph /\ ps ) -> th ) $.
pm5.21nd.2 $e |- ( ( ph /\ ch ) -> th ) $.
pm5.21nd.3 $e |- ( th -> ( ps <-> ch ) ) $.
pm5.21nd $p |- ( ph -> ( ps <-> ch ) ) $= ( ex wb wi a1i pm5.21ndd ) ADBCABDEHACDFHDBCIJAGKL $.
$}
pm3.35 $p |- ( ( ph /\ ( ph -> ps ) ) -> ps ) $= ( wi pm2.27 imp ) AABCBABDE $.
${
pm5.74da.1 $e |- ( ( ph /\ ps ) -> ( ch <-> th ) ) $.
pm5.74da $p |- ( ph -> ( ( ps -> ch ) <-> ( ps -> th ) ) ) $= ( wb ex pm5.74d ) ABCDABCDFEGH $.
$}
bitr $p |- ( ( ( ph <-> ps ) /\ ( ps <-> ch ) ) -> ( ph <-> ch ) ) $= ( wb bibi1 biimpar ) ABDACDBCDABCEF $.
biantr $p |- ( ( ( ph <-> ps ) /\ ( ch <-> ps ) ) -> ( ph <-> ch ) ) $= ( wb id bibi2d biimparc ) CBDZACDABDHCBAHEFG $.
pm4.14 $p |- ( ( ( ph /\ ps ) -> ch ) <-> ( ( ph /\ -. ch ) -> -. ps ) ) $= ( wi wn wa con34b imbi2i impexp 3bitr4i ) ABCDZDACEZBEZDZDABFCDALFMDKNABCGH ABCIALMIJ $.
pm3.37 $p |- ( ( ( ph /\ ps ) -> ch ) -> ( ( ph /\ -. ch ) -> -. ps ) ) $= ( wa wi wn pm4.14 biimpi ) ABDCEACFDBFEABCGH $.
anim12 $p |- ( ( ( ph -> ps ) /\ ( ch -> th ) ) -> ( ( ph /\ ch ) -> ( ps /\ th ) ) ) $= ( wi id im2anan9 ) ABEZABCDEZCDHFIFG $.
pm3.4 $p |- ( ( ph /\ ps ) -> ( ph -> ps ) ) $= ( wa simpr a1d ) ABCBAABDE $.
${
exbiri.1 $e |- ( ( ph /\ ps ) -> ( ch <-> th ) ) $.
exbiri $p |- ( ph -> ( ps -> ( th -> ch ) ) ) $= ( wa biimpar exp31 ) ABDCABFCDEGH $.
$}
${
pm2.61ian.1 $e |- ( ( ph /\ ps ) -> ch ) $.
pm2.61ian.2 $e |- ( ( -. ph /\ ps ) -> ch ) $.
pm2.61ian $p |- ( ps -> ch ) $= ( wi ex wn pm2.61i ) ABCFABCDGAHBCEGI $.
$}
${
pm2.61dan.1 $e |- ( ( ph /\ ps ) -> ch ) $.
pm2.61dan.2 $e |- ( ( ph /\ -. ps ) -> ch ) $.
pm2.61dan $p |- ( ph -> ch ) $= ( ex wn pm2.61d ) ABCABCDFABGCEFH $.
$}
${
pm2.61ddan.1 $e |- ( ( ph /\ ps ) -> th ) $.
pm2.61ddan.2 $e |- ( ( ph /\ ch ) -> th ) $.
pm2.61ddan.3 $e |- ( ( ph /\ ( -. ps /\ -. ch ) ) -> th ) $.
pm2.61ddan $p |- ( ph -> th ) $= ( wn wa adantlr anassrs pm2.61dan ) ABDEABHZICDACDMFJAMCHDGKLL $.
$}
${
pm2.61dda.1 $e |- ( ( ph /\ -. ps ) -> th ) $.
pm2.61dda.2 $e |- ( ( ph /\ -. ch ) -> th ) $.
pm2.61dda.3 $e |- ( ( ph /\ ( ps /\ ch ) ) -> th ) $.
pm2.61dda $p |- ( ph -> th ) $= ( wa anassrs wn adantlr pm2.61dan ) ABDABHCDABCDGIACJDBFKLEL $.
$}
${
mtand.1 $e |- ( ph -> -. ch ) $.
mtand.2 $e |- ( ( ph /\ ps ) -> ch ) $.
mtand $p |- ( ph -> -. ps ) $= ( ex mtod ) ABCDABCEFG $.
$}
${
pm2.65da.1 $e |- ( ( ph /\ ps ) -> ch ) $.
pm2.65da.2 $e |- ( ( ph /\ ps ) -> -. ch ) $.
pm2.65da $p |- ( ph -> -. ps ) $= ( ex wn pm2.65d ) ABCABCDFABCGEFH $.
$}
${
condan.1 $e |- ( ( ph /\ -. ps ) -> ch ) $.
condan.2 $e |- ( ( ph /\ -. ps ) -> -. ch ) $.
condan $p |- ( ph -> ps ) $= ( wn pm2.65da notnotrd ) ABABFCDEGH $.
$}
biadan $p |- ( ( ph -> ps ) <-> ( ( ps -> ( ph <-> ch ) ) <-> ( ph <-> ( ps /\ ch ) ) ) ) $= ( wi wa wb pm4.71r bicom pm5.32 bibi12i biluk 3bitr4ri 3bitri ) ABDABAEZFNA FZBACFDZABCEZFZFZABGANHRPFQAFZNQFZFSORTPUAAQHBACIJPRHNAQKLM $.
${
biadani.1 $e |- ( ph -> ps ) $.
biadani $p |- ( ( ps -> ( ph <-> ch ) ) <-> ( ph <-> ( ps /\ ch ) ) ) $= ( wi wb wa biadan mpbi ) ABEBACFEABCGFFDABCHI $.
biadaniALT $p |- ( ( ps -> ( ph <-> ch ) ) <-> ( ph <-> ( ps /\ ch ) ) ) $= ( wb wi wa pm5.32 pm4.71ri bibi1i bitr4i ) BACEFBAGZBCGZEAMEBACHALMABDIJK $.
biadanii.2 $e |- ( ps -> ( ph <-> ch ) ) $.
biadanii $p |- ( ph <-> ( ps /\ ch ) ) $= ( wb wi wa biadani mpbi ) BACFGABCHFEABCDIJ $.
$}
${
biadanid.1 $e |- ( ( ph /\ ps ) -> ch ) $.
biadanid.2 $e |- ( ( ph /\ ch ) -> ( ps <-> th ) ) $.
biadanid $p |- ( ph -> ( ps <-> ( ch /\ th ) ) ) $= ( wa biimpa an32s mpdan jca biimpar anasss impbida ) ABCDGABGZCDEOCDEACBD ACGZBDFHIJKACDBPBDFLMN $.
$}
pm5.1 $p |- ( ( ph /\ ps ) -> ( ph <-> ps ) ) $= ( wb pm5.501 biimpa ) ABABCABDE $.
pm5.21 $p |- ( ( -. ph /\ -. ps ) -> ( ph <-> ps ) ) $= ( wn wb pm5.21im imp ) ACBCABDABEF $.
pm5.35 $p |- ( ( ( ph -> ps ) /\ ( ph -> ch ) ) -> ( ph -> ( ps <-> ch ) ) ) $= ( wi wa pm5.1 pm5.74rd ) ABDZACDZEABCHIFG $.
abai $p |- ( ( ph /\ ps ) <-> ( ph /\ ( ph -> ps ) ) ) $= ( wi biimt pm5.32i ) ABABCABDE $.
abab $p |- ( ( ph /\ ps ) <-> ( ph /\ ( ph <-> ps ) ) ) $= ( wa wb simpl pm5.1 jca wi biimp anim2i abai sylibr impbii ) ABCZAABDZCZNAO ABEABFGPAABHZCNOQAABIJABKLM $.
pm4.45im $p |- ( ph <-> ( ph /\ ( ps -> ph ) ) ) $= ( wi ax-1 pm4.71i ) ABACABDE $.
impimprbi $p |- ( ( ph <-> ps ) <-> ( ( ph -> ps ) <-> ( ps -> ph ) ) ) $= ( wb wi wa dfbi2 pm5.1 sylbi impbi wn pm2.521 pm2.24d bija impbii ) ABCZABD ZBADZCZOPQERABFPQGHPQOABIPJQOABKLMN $.
nan $p |- ( ( ph -> -. ( ps /\ ch ) ) <-> ( ( ph /\ ps ) -> -. ch ) ) $= ( wa wn wi impexp imnan imbi2i bitr2i ) ABDCEZFABKFZFABCDEZFABKGLMABCHIJ $.
pm5.31 $p |- ( ( ch /\ ( ph -> ps ) ) -> ( ph -> ( ps /\ ch ) ) ) $= ( wi wa simpr simpl jctird ) CABDZEABCCIFCIGH $.
pm5.31r $p |- ( ( ch /\ ( ph -> ps ) ) -> ( ph -> ( ch /\ ps ) ) ) $= ( wi ax-1 id anim12ii ) CACABDZBCAEHFG $.
pm4.15 $p |- ( ( ( ph /\ ps ) -> -. ch ) <-> ( ( ps /\ ch ) -> -. ph ) ) $= ( wa wn wi con2b nan bitr2i ) BCDZAEFAJEFABDCEFJAGABCHI $.
pm5.36 $p |- ( ( ph /\ ( ph <-> ps ) ) <-> ( ps /\ ( ph <-> ps ) ) ) $= ( wb id pm5.32ri ) ABCZABFDE $.
annotanannot $p |- ( ( ph /\ -. ( ph /\ ps ) ) <-> ( ph /\ -. ps ) ) $= ( wa wn ibar bicomd notbid pm5.32i ) AABCZDBDAIBABIABEFGH $.
pm5.33 $p |- ( ( ph /\ ( ps -> ch ) ) <-> ( ph /\ ( ( ph /\ ps ) -> ch ) ) ) $= ( wi wa ibar imbi1d pm5.32i ) ABCDABEZCDABICABFGH $.
${
syl12anc.1 $e |- ( ph -> ps ) $.
syl12anc.2 $e |- ( ph -> ch ) $.
syl12anc.3 $e |- ( ph -> th ) $.
${
syl12anc.4 $e |- ( ( ps /\ ( ch /\ th ) ) -> ta ) $.
syl12anc $p |- ( ph -> ta ) $= ( wa jca syl2anc ) ABCDJEFACDGHKIL $.
$}
${
syl21anc.4 $e |- ( ( ( ps /\ ch ) /\ th ) -> ta ) $.
syl21anc $p |- ( ph -> ta ) $= ( wa jca syl2anc ) ABCJDEABCFGKHIL $.
$}
${
syl22anc.4 $e |- ( ph -> ta ) $.
syl22anc.5 $e |- ( ( ( ps /\ ch ) /\ ( th /\ ta ) ) -> et ) $.
syl22anc $p |- ( ph -> et ) $= ( wa jca syl12anc ) ABCLDEFABCGHMIJKN $.
$}
$}
${
bibiad.1 $e |- ( ( ph /\ ps ) -> th ) $.
bibiad.2 $e |- ( ( ph /\ ch ) -> th ) $.
bibiad.3 $e |- ( ( ph /\ th ) -> ( ps <-> ch ) ) $.
bibiad $p |- ( ph -> ( ps <-> ch ) ) $= ( wa simpl simpr biimpa syl21anc biimpar impbida ) ABCABHADBCABIEABJADHZB CGKLACHADCBACIFACJOBCGMLN $.
$}
${
syl1111anc.1 $e |- ( ph -> ps ) $.
syl1111anc.2 $e |- ( ph -> ch ) $.
syl1111anc.3 $e |- ( ph -> th ) $.
syl1111anc.4 $e |- ( ph -> ta ) $.
syl1111anc.5 $e |- ( ( ( ( ps /\ ch ) /\ th ) /\ ta ) -> et ) $.
syl1111anc $p |- ( ph -> et ) $= ( wa jca syl21anc ) ABCLDEFABCGHMIJKN $.
$}
${
syldbl2.1 $e |- ( ( ph /\ ps ) -> ( ps -> th ) ) $.
syldbl2 $p |- ( ( ph /\ ps ) -> th ) $= ( wa com12 anabsi7 ) ABCABEBCDFG $.
$}
${
mpsyl4anc.1 $e |- ph $.
mpsyl4anc.2 $e |- ps $.
mpsyl4anc.3 $e |- ch $.
mpsyl4anc.4 $e |- ( th -> ta ) $.
mpsyl4anc.5 $e |- ( ( ( ( ph /\ ps ) /\ ch ) /\ ta ) -> et ) $.
mpsyl4anc $p |- ( th -> et ) $= ( a1i syl1111anc ) DABCEFADGLBDHLCDILJKM $.
$}
pm4.87 $p |- ( ( ( ( ( ph /\ ps ) -> ch ) <-> ( ph -> ( ps -> ch ) ) ) /\ ( ( ph -> ( ps -> ch ) ) <-> ( ps -> ( ph -> ch ) ) ) ) /\ ( ( ps -> ( ph -> ch ) ) <-> ( ( ps /\ ph ) -> ch ) ) ) $= ( wa wi wb impexp bi2.04 pm3.2i bicomi ) ABDCEABCEEZFZKBACEEZFZDMBADCEZFLNA BCGABCHIOMBACGJI $.
bimsc1 $p |- ( ( ( ph -> ps ) /\ ( ch <-> ( ps /\ ph ) ) ) -> ( ch <-> ph ) ) $= ( wa wb wi id simpr ancr impbid2 sylan9bbr ) CBADZEZCLABFZAMGNLABAHABIJK $.
${
a2and.1 $e |- ( ph -> ( ( ps /\ rh ) -> ( ta -> th ) ) ) $.
a2and.2 $e |- ( ph -> ( ( ps /\ rh ) -> ch ) ) $.
a2and $p |- ( ph -> ( ( ( ps /\ ch ) -> ta ) -> ( ( ps /\ rh ) -> th ) ) ) $= ( wa wi expd imdistand imim1 com3l syl6c com23 ) ABFIZBCIZEJZDAQEDJZRSDJG ABFCABFCHKLSTRDREDMNOP $.
$}
${
animpimp2impd.1 $e |- ( ( ps /\ ph ) -> ( ch -> ( th -> et ) ) ) $.
animpimp2impd.2 $e |- ( ( ps /\ ( ph /\ th ) ) -> ( et -> ta ) ) $.
animpimp2impd $p |- ( ph -> ( ( ps -> ch ) -> ( ps -> ( th -> ta ) ) ) ) $= ( wi wa expr a2d syld expcom ) ABCDEIZBACOIBAJZCDFIOGPDFEBADFEIHKLMNL $.
$}
$c \/ $.
wo $a wff ( ph \/ ps ) $.
df-or $a |- ( ( ph \/ ps ) <-> ( -. ph -> ps ) ) $.
pm4.64 $p |- ( ( -. ph -> ps ) <-> ( ph \/ ps ) ) $= ( wo wn wi df-or bicomi ) ABCADBEABFG $.
pm4.66 $p |- ( ( -. ph -> -. ps ) <-> ( ph \/ -. ps ) ) $= ( wn pm4.64 ) ABCD $.
pm2.53 $p |- ( ( ph \/ ps ) -> ( -. ph -> ps ) ) $= ( wo wn wi df-or biimpi ) ABCADBEABFG $.
pm2.54 $p |- ( ( -. ph -> ps ) -> ( ph \/ ps ) ) $= ( wo wn wi df-or biimpri ) ABCADBEABFG $.
imor $p |- ( ( ph -> ps ) <-> ( -. ph \/ ps ) ) $= ( wi wn wo notnotb imbi1i df-or bitr4i ) ABCADZDZBCJBEAKBAFGJBHI $.
${
imori.1 $e |- ( ph -> ps ) $.
imori $p |- ( -. ph \/ ps ) $= ( wi wn wo imor mpbi ) ABDAEBFCABGH $.
$}
${
imorri.1 $e |- ( -. ph \/ ps ) $.
imorri $p |- ( ph -> ps ) $= ( wi wn wo imor mpbir ) ABDAEBFCABGH $.
$}
pm4.62 $p |- ( ( ph -> -. ps ) <-> ( -. ph \/ -. ps ) ) $= ( wn imor ) ABCD $.
${
jaoi.1 $e |- ( ph -> ps ) $.
jaoi.2 $e |- ( ch -> ps ) $.
jaoi $p |- ( ( ph \/ ch ) -> ps ) $= ( wo wn pm2.53 syl6 pm2.61d2 ) ACFZABKAGCBACHEIDJ $.
$}
${
jao1i.1 $e |- ( ps -> ( ch -> ph ) ) $.
jao1i $p |- ( ( ph \/ ps ) -> ( ch -> ph ) ) $= ( wi ax-1 jaoi ) ACAEBACFDG $.
$}
${
jaod.1 $e |- ( ph -> ( ps -> ch ) ) $.
jaod.2 $e |- ( ph -> ( th -> ch ) ) $.
jaod $p |- ( ph -> ( ( ps \/ th ) -> ch ) ) $= ( wo wi com12 jaoi ) BDGACBACHDABCEIADCFIJI $.
jaod.3 $e |- ( ph -> ( ps \/ th ) ) $.
mpjaod $p |- ( ph -> ch ) $= ( wo jaod mpd ) ABDHCGABCDEFIJ $.
$}
${
ori.1 $e |- ( ph \/ ps ) $.
ori $p |- ( -. ph -> ps ) $= ( wo wn wi df-or mpbi ) ABDAEBFCABGH $.
$}
${
orri.1 $e |- ( -. ph -> ps ) $.
orri $p |- ( ph \/ ps ) $= ( wo wn wi df-or mpbir ) ABDAEBFCABGH $.
$}
${
orrd.1 $e |- ( ph -> ( -. ps -> ch ) ) $.
orrd $p |- ( ph -> ( ps \/ ch ) ) $= ( wn wi wo pm2.54 syl ) ABECFBCGDBCHI $.
$}
${
ord.1 $e |- ( ph -> ( ps \/ ch ) ) $.
ord $p |- ( ph -> ( -. ps -> ch ) ) $= ( wo wn wi df-or sylib ) ABCEBFCGDBCHI $.
$}
${
orci.1 $e |- ph $.
orci $p |- ( ph \/ ps ) $= ( pm2.24i orri ) ABABCDE $.
olci $p |- ( ps \/ ph ) $= ( wn a1i orri ) BAABDCEF $.
$}
orc $p |- ( ph -> ( ph \/ ps ) ) $= ( pm2.24 orrd ) AABABCD $.
olc $p |- ( ph -> ( ps \/ ph ) ) $= ( wn ax-1 orrd ) ABAABCDE $.
pm1.4 $p |- ( ( ph \/ ps ) -> ( ps \/ ph ) ) $= ( wo olc orc jaoi ) ABACBABDBAEF $.
orcom $p |- ( ( ph \/ ps ) <-> ( ps \/ ph ) ) $= ( wo pm1.4 impbii ) ABCBACABDBADE $.
${
orcomd.1 $e |- ( ph -> ( ps \/ ch ) ) $.
orcomd $p |- ( ph -> ( ch \/ ps ) ) $= ( wo orcom sylib ) ABCECBEDBCFG $.
$}
${
orcoms.1 $e |- ( ( ph \/ ps ) -> ch ) $.
orcoms $p |- ( ( ps \/ ph ) -> ch ) $= ( wo pm1.4 syl ) BAEABECBAFDG $.
$}
${
orcd.1 $e |- ( ph -> ps ) $.
orcd $p |- ( ph -> ( ps \/ ch ) ) $= ( wo orc syl ) ABBCEDBCFG $.
olcd $p |- ( ph -> ( ch \/ ps ) ) $= ( orcd orcomd ) ABCABCDEF $.
$}
${
orcs.1 $e |- ( ( ph \/ ps ) -> ch ) $.
orcs $p |- ( ph -> ch ) $= ( wo orc syl ) AABECABFDG $.
$}
${
olcs.1 $e |- ( ( ph \/ ps ) -> ch ) $.
olcs $p |- ( ps -> ch ) $= ( orcoms orcs ) BACABCDEF $.
$}
${
olcnd.1 $e |- ( ph -> ( ps \/ ch ) ) $.
olcnd.2 $e |- ( ph -> -. ch ) $.
olcnd $p |- ( ph -> ps ) $= ( ord mt3d ) ABCEABCDFG $.
$}
${
orcnd.1 $e |- ( ph -> ( ps \/ ch ) ) $.
orcnd.2 $e |- ( ph -> -. ps ) $.
orcnd $p |- ( ph -> ch ) $= ( orcomd olcnd ) ACBABCDFEG $.
$}
${
mtord.1 $e |- ( ph -> -. ch ) $.
mtord.2 $e |- ( ph -> -. th ) $.
mtord.3 $e |- ( ph -> ( ps -> ( ch \/ th ) ) ) $.
mtord $p |- ( ph -> -. ps ) $= ( wo wn pm2.53 syl6ci mtod ) ABDFABCDHCIDGECDJKL $.
$}
${
pm3.2ni.1 $e |- -. ph $.
pm3.2ni.2 $e |- -. ps $.
pm3.2ni $p |- -. ( ph \/ ps ) $= ( wo id pm2.21i jaoi mto ) ABEACAABAFBADGHI $.
$}
pm2.45 $p |- ( -. ( ph \/ ps ) -> -. ph ) $= ( wo orc con3i ) AABCABDE $.
pm2.46 $p |- ( -. ( ph \/ ps ) -> -. ps ) $= ( wo olc con3i ) BABCBADE $.
pm2.47 $p |- ( -. ( ph \/ ps ) -> ( -. ph \/ ps ) ) $= ( wo wn pm2.45 orcd ) ABCDADBABEF $.
pm2.48 $p |- ( -. ( ph \/ ps ) -> ( ph \/ -. ps ) ) $= ( wo wn pm2.46 olcd ) ABCDBDAABEF $.
pm2.49 $p |- ( -. ( ph \/ ps ) -> ( -. ph \/ -. ps ) ) $= ( wo wn pm2.46 olcd ) ABCDBDADABEF $.
norbi $p |- ( -. ( ph \/ ps ) -> ( ph <-> ps ) ) $= ( wo orc olc pm5.21ni ) AABCBABDBAEF $.
nbior $p |- ( -. ( ph <-> ps ) -> ( ph \/ ps ) ) $= ( wo wb norbi con1i ) ABCABDABEF $.
orel1 $p |- ( -. ph -> ( ( ph \/ ps ) -> ps ) ) $= ( wo wn pm2.53 com12 ) ABCADBABEF $.
pm2.25 $p |- ( ph \/ ( ( ph \/ ps ) -> ps ) ) $= ( wo wi orel1 orri ) AABCBDABEF $.
orel2 $p |- ( -. ph -> ( ( ps \/ ph ) -> ps ) ) $= ( wn idd pm2.21 jaod ) ACZBBAGBDABEF $.
pm2.67-2 $p |- ( ( ( ph \/ ch ) -> ps ) -> ( ph -> ps ) ) $= ( wo orc imim1i ) AACDBACEF $.
pm2.67 $p |- ( ( ( ph \/ ps ) -> ps ) -> ( ph -> ps ) ) $= ( pm2.67-2 ) ABBC $.
curryax $p |- ( ph \/ ( ph -> ps ) ) $= ( wi pm2.21 orri ) AABCABDE $.
exmid $p |- ( ph \/ -. ph ) $= ( wn id orri ) AABZECD $.
exmidd $p |- ( ph -> ( ps \/ -. ps ) ) $= ( wn wo exmid a1i ) BBCDABEF $.
pm2.1 $p |- ( -. ph \/ ph ) $= ( id imori ) AAABC $.
pm2.13 $p |- ( ph \/ -. -. -. ph ) $= ( wn notnot orri ) AABZBBECD $.
pm2.621 $p |- ( ( ph -> ps ) -> ( ( ph \/ ps ) -> ps ) ) $= ( wi id idd jaod ) ABCZABBGDGBEF $.
pm2.62 $p |- ( ( ph \/ ps ) -> ( ( ph -> ps ) -> ps ) ) $= ( wi wo pm2.621 com12 ) ABCABDBABEF $.
pm2.68 $p |- ( ( ( ph -> ps ) -> ps ) -> ( ph \/ ps ) ) $= ( wi jarl orrd ) ABCBCABABBDE $.
dfor2 $p |- ( ( ph \/ ps ) <-> ( ( ph -> ps ) -> ps ) ) $= ( wo wi pm2.62 pm2.68 impbii ) ABCABDBDABEABFG $.
pm2.07 $p |- ( ph -> ( ph \/ ph ) ) $= ( olc ) AAB $.
pm1.2 $p |- ( ( ph \/ ph ) -> ph ) $= ( id jaoi ) AAAABZDC $.
oridm $p |- ( ( ph \/ ph ) <-> ph ) $= ( wo pm1.2 pm2.07 impbii ) AABAACADE $.
pm4.25 $p |- ( ph <-> ( ph \/ ph ) ) $= ( wo oridm bicomi ) AABAACD $.
pm2.4 $p |- ( ( ph \/ ( ph \/ ps ) ) -> ( ph \/ ps ) ) $= ( wo orc id jaoi ) AABCZGABDGEF $.
pm2.41 $p |- ( ( ps \/ ( ph \/ ps ) ) -> ( ph \/ ps ) ) $= ( wo olc id jaoi ) BABCZGBADGEF $.
${
orim12i.1 $e |- ( ph -> ps ) $.
orim12i.2 $e |- ( ch -> th ) $.
orim12i $p |- ( ( ph \/ ch ) -> ( ps \/ th ) ) $= ( wo orcd olcd jaoi ) ABDGCABDEHCDBFIJ $.
$}
${
orim1i.1 $e |- ( ph -> ps ) $.
orim1i $p |- ( ( ph \/ ch ) -> ( ps \/ ch ) ) $= ( id orim12i ) ABCCDCEF $.
orim2i $p |- ( ( ch \/ ph ) -> ( ch \/ ps ) ) $= ( id orim12i ) CCABCEDF $.
$}
${
orim12dALT.1 $e |- ( ph -> ( ps -> ch ) ) $.
orim12dALT.2 $e |- ( ph -> ( th -> ta ) ) $.
orim12dALT $p |- ( ph -> ( ( ps \/ th ) -> ( ch \/ ta ) ) ) $= ( wo wn wi pm2.53 con3d imim12d pm2.54 syl56 ) BDHBIZDJACIZEJCEHBDKAQPDEA BCFLGMCENO $.
$}
${
orbi2i.1 $e |- ( ph <-> ps ) $.
orbi2i $p |- ( ( ch \/ ph ) <-> ( ch \/ ps ) ) $= ( wo biimpi orim2i biimpri impbii ) CAECBEABCABDFGBACABDHGI $.
orbi1i $p |- ( ( ph \/ ch ) <-> ( ps \/ ch ) ) $= ( wo orcom orbi2i 3bitri ) ACECAECBEBCEACFABCDGCBFH $.
$}
${
orbi12i.1 $e |- ( ph <-> ps ) $.
orbi12i.2 $e |- ( ch <-> th ) $.
orbi12i $p |- ( ( ph \/ ch ) <-> ( ps \/ th ) ) $= ( wo orbi2i orbi1i bitri ) ACGADGBDGCDAFHABDEIJ $.
$}
${
bid.1 $e |- ( ph -> ( ps <-> ch ) ) $.
orbi2d $p |- ( ph -> ( ( th \/ ps ) <-> ( th \/ ch ) ) ) $= ( wn wi wo imbi2d df-or 3bitr4g ) ADFZBGLCGDBHDCHABCLEIDBJDCJK $.
orbi1d $p |- ( ph -> ( ( ps \/ th ) <-> ( ch \/ th ) ) ) $= ( wo orbi2d orcom 3bitr4g ) ADBFDCFBDFCDFABCDEGBDHCDHI $.
$}
orbi1 $p |- ( ( ph <-> ps ) -> ( ( ph \/ ch ) <-> ( ps \/ ch ) ) ) $= ( wb id orbi1d ) ABDZABCGEF $.
${
bi12d.1 $e |- ( ph -> ( ps <-> ch ) ) $.
bi12d.2 $e |- ( ph -> ( th <-> ta ) ) $.
orbi12d $p |- ( ph -> ( ( ps \/ th ) <-> ( ch \/ ta ) ) ) $= ( wo orbi1d orbi2d bitrd ) ABDHCDHCEHABCDFIADECGJK $.
$}
pm1.5 $p |- ( ( ph \/ ( ps \/ ch ) ) -> ( ps \/ ( ph \/ ch ) ) ) $= ( wo orc olcd olc orim2i jaoi ) ABACDZDBCDAJBACEFCJBCAGHI $.
or12 $p |- ( ( ph \/ ( ps \/ ch ) ) <-> ( ps \/ ( ph \/ ch ) ) ) $= ( wo pm1.5 impbii ) ABCDDBACDDABCEBACEF $.
orass $p |- ( ( ( ph \/ ps ) \/ ch ) <-> ( ph \/ ( ps \/ ch ) ) ) $= ( wo orcom or12 orbi2i 3bitri ) ABDZCDCIDACBDZDABCDZDICECABFJKACBEGH $.
pm2.31 $p |- ( ( ph \/ ( ps \/ ch ) ) -> ( ( ph \/ ps ) \/ ch ) ) $= ( wo orass biimpri ) ABDCDABCDDABCEF $.
pm2.32 $p |- ( ( ( ph \/ ps ) \/ ch ) -> ( ph \/ ( ps \/ ch ) ) ) $= ( wo orass biimpi ) ABDCDABCDDABCEF $.
pm2.3 $p |- ( ( ph \/ ( ps \/ ch ) ) -> ( ph \/ ( ch \/ ps ) ) ) $= ( wo pm1.4 orim2i ) BCDCBDABCEF $.
or32 $p |- ( ( ( ph \/ ps ) \/ ch ) <-> ( ( ph \/ ch ) \/ ps ) ) $= ( wo orass or12 orcom 3bitri ) ABDCDABCDDBACDZDIBDABCEABCFBIGH $.
or4 $p |- ( ( ( ph \/ ps ) \/ ( ch \/ th ) ) <-> ( ( ph \/ ch ) \/ ( ps \/ th ) ) ) $= ( wo or12 orbi2i orass 3bitr4i ) ABCDEZEZEACBDEZEZEABEJEACELEKMABCDFGABJHAC LHI $.
or42 $p |- ( ( ( ph \/ ps ) \/ ( ch \/ th ) ) <-> ( ( ph \/ ch ) \/ ( th \/ ps ) ) ) $= ( wo or4 orcom orbi2i bitri ) ABECDEEACEZBDEZEJDBEZEABCDFKLJBDGHI $.
orordi $p |- ( ( ph \/ ( ps \/ ch ) ) <-> ( ( ph \/ ps ) \/ ( ph \/ ch ) ) ) $= ( wo oridm orbi1i or4 bitr3i ) ABCDZDAADZIDABDACDDJAIAEFAABCGH $.
orordir $p |- ( ( ( ph \/ ps ) \/ ch ) <-> ( ( ph \/ ch ) \/ ( ps \/ ch ) ) ) $= ( wo oridm orbi2i or4 bitr3i ) ABDZCDICCDZDACDBCDDJCICEFABCCGH $.
orimdi $p |- ( ( ph \/ ( ps -> ch ) ) <-> ( ( ph \/ ps ) -> ( ph \/ ch ) ) ) $= ( wn wi wo imdi df-or imbi12i 3bitr4i ) ADZBCEZEKBEZKCEZEALFABFZACFZEKBCGAL HOMPNABHACHIJ $.
pm2.76 $p |- ( ( ph \/ ( ps -> ch ) ) -> ( ( ph \/ ps ) -> ( ph \/ ch ) ) ) $= ( wi wo orimdi biimpi ) ABCDEABEACEDABCFG $.
pm2.85 $p |- ( ( ( ph \/ ps ) -> ( ph \/ ch ) ) -> ( ph \/ ( ps -> ch ) ) ) $= ( wi wo orimdi biimpri ) ABCDEABEACEDABCFG $.
pm2.75 $p |- ( ( ph \/ ps ) -> ( ( ph \/ ( ps -> ch ) ) -> ( ph \/ ch ) ) ) $= ( wi wo pm2.76 com12 ) ABCDEABEACEABCFG $.
pm4.78 $p |- ( ( ( ph -> ps ) \/ ( ph -> ch ) ) <-> ( ph -> ( ps \/ ch ) ) ) $= ( wn wo wi orordi imor orbi12i 3bitr4ri ) ADZBCEZEKBEZKCEZEALFABFZACFZEKBCG ALHOMPNABHACHIJ $.
biort $p |- ( ph -> ( ph <-> ( ph \/ ps ) ) ) $= ( wo id orc 2thd ) AAABCADABEF $.
biorf $p |- ( -. ph -> ( ps <-> ( ph \/ ps ) ) ) $= ( wn wo olc orel1 impbid2 ) ACBABDBAEABFG $.
biortn $p |- ( ph -> ( ps <-> ( -. ph \/ ps ) ) ) $= ( wn wo wb notnot biorf syl ) AACZCBIBDEAFIBGH $.
${
biorfi.1 $e |- -. ph $.
biorfi $p |- ( ps <-> ( ph \/ ps ) ) $= ( wn wo wb biorf ax-mp ) ADBABEFCABGH $.
biorfri $p |- ( ps <-> ( ps \/ ph ) ) $= ( wo biorfi orcom bitri ) BABDBADABCEABFG $.
$}
pm2.26 $p |- ( -. ph \/ ( ( ph -> ps ) -> ps ) ) $= ( wi pm2.27 imori ) AABCBCABDE $.
pm2.63 $p |- ( ( ph \/ ps ) -> ( ( -. ph \/ ps ) -> ps ) ) $= ( wo wn pm2.53 idd jaod ) ABCZADBBABEHBFG $.
pm2.64 $p |- ( ( ph \/ ps ) -> ( ( ph \/ -. ps ) -> ph ) ) $= ( wn wo orel2 jao1i com12 ) ABCZDABDZAAHIBAEFG $.
pm2.42 $p |- ( ( -. ph \/ ( ph -> ps ) ) -> ( ph -> ps ) ) $= ( wn wi pm2.21 id jaoi ) ACABDZHABEHFG $.
pm5.11g $p |- ( ( ph -> ps ) \/ ( -. ph -> ch ) ) $= ( wi wn pm2.5g orri ) ABDAECDABCFG $.
pm5.11 $p |- ( ( ph -> ps ) \/ ( -. ph -> ps ) ) $= ( pm5.11g ) ABBC $.
pm5.12 $p |- ( ( ph -> ps ) \/ ( ph -> -. ps ) ) $= ( wi wn pm2.51 orri ) ABCABDCABEF $.
pm5.14 $p |- ( ( ph -> ps ) \/ ( ps -> ch ) ) $= ( wi pm2.521g orri ) ABDBCDABCEF $.
pm5.13 $p |- ( ( ph -> ps ) \/ ( ps -> ph ) ) $= ( pm5.14 ) ABAC $.
pm5.55 $p |- ( ( ( ph \/ ps ) <-> ph ) \/ ( ( ph \/ ps ) <-> ps ) ) $= ( wo wb biort bicomd wn biorf nsyl5 orri ) ABCZADZKBDZALMAAKABEFAGBKABHFIJ $.
pm4.72 $p |- ( ( ph -> ps ) <-> ( ps <-> ( ph \/ ps ) ) ) $= ( wi wo wb olc pm2.621 impbid2 orc biimpr syl5 impbii ) ABCZBABDZEZMBNBAFAB GHANOBABIBNJKL $.
imimorb $p |- ( ( ( ps -> ch ) -> ( ph -> ch ) ) <-> ( ph -> ( ps \/ ch ) ) ) $= ( wi wo bi2.04 dfor2 imbi2i bitr4i ) BCDZACDDAJCDZDABCEZDJACFLKABCGHI $.
oibabs $p |- ( ( ( ph \/ ps ) -> ( ph <-> ps ) ) <-> ( ph <-> ps ) ) $= ( wo wb wi norbi id ja ax-1 impbii ) ABCZABDZELKLLABFLGHLKIJ $.
orbidi $p |- ( ( ph \/ ( ps <-> ch ) ) <-> ( ( ph \/ ps ) <-> ( ph \/ ch ) ) ) $= ( wn wb wi wo pm5.74 df-or bibi12i 3bitr4i ) ADZBCEZFLBFZLCFZEAMGABGZACGZEL BCHAMIPNQOABIACIJK $.
pm5.7 $p |- ( ( ( ph \/ ch ) <-> ( ps \/ ch ) ) <-> ( ch \/ ( ph <-> ps ) ) ) $= ( wb wo orbidi orcom bibi12i bitr2i ) CABDECAEZCBEZDACEZBCEZDCABFJLKMCAGCBG HI $.
${
jaao.1 $e |- ( ph -> ( ps -> ch ) ) $.
jaao.2 $e |- ( th -> ( ta -> ch ) ) $.
jaao $p |- ( ( ph /\ th ) -> ( ( ps \/ ta ) -> ch ) ) $= ( wa wi adantr adantl jaod ) ADHBCEABCIDFJDECIAGKL $.
jaoa $p |- ( ( ph \/ th ) -> ( ( ps /\ ta ) -> ch ) ) $= ( wa wi adantrd adantld jaoi ) ABEHCIDABCEFJDECBGKL $.
$}
${
jaoian.1 $e |- ( ( ph /\ ps ) -> ch ) $.
jaoian.2 $e |- ( ( th /\ ps ) -> ch ) $.
jaoian $p |- ( ( ( ph \/ th ) /\ ps ) -> ch ) $= ( wo wi ex jaoi imp ) ADGBCABCHDABCEIDBCFIJK $.
$}
${
jaodan.1 $e |- ( ( ph /\ ps ) -> ch ) $.
jaodan.2 $e |- ( ( ph /\ th ) -> ch ) $.
jaodan $p |- ( ( ph /\ ( ps \/ th ) ) -> ch ) $= ( wo ex jaod imp ) ABDGCABCDABCEHADCFHIJ $.
jaodan.3 $e |- ( ph -> ( ps \/ th ) ) $.
mpjaodan $p |- ( ph -> ch ) $= ( wo jaodan mpdan ) ABDHCGABCDEFIJ $.
$}
pm3.44 $p |- ( ( ( ps -> ph ) /\ ( ch -> ph ) ) -> ( ( ps \/ ch ) -> ph ) ) $= ( wi id jaao ) BADZBACADZCGEHEF $.
jao $p |- ( ( ph -> ps ) -> ( ( ch -> ps ) -> ( ( ph \/ ch ) -> ps ) ) ) $= ( wi wo pm3.44 ex ) ABDCBDACEBDBACFG $.
jaob $p |- ( ( ( ph \/ ch ) -> ps ) <-> ( ( ph -> ps ) /\ ( ch -> ps ) ) ) $= ( wo wi wa pm2.67-2 olc imim1i jca pm3.44 impbii ) ACDZBEZABEZCBEZFNOPABCGC MBCAHIJBACKL $.
${
jaodd.1 $e |- ( ph -> ( ps -> ( ch -> th ) ) ) $.
jaodd.2 $e |- ( ph -> ( ps -> ( ta -> th ) ) ) $.
jaodd $p |- ( ph -> ( ps -> ( ( ch \/ ta ) -> th ) ) ) $= ( wi wo jao syl6c ) ABCDHEDHCEIDHFGCDEJK $.
$}
pm4.77 $p |- ( ( ( ps -> ph ) /\ ( ch -> ph ) ) <-> ( ( ps \/ ch ) -> ph ) ) $= ( wo wi wa jaob bicomi ) BCDAEBAECAEFBACGH $.
pm3.48 $p |- ( ( ( ph -> ps ) /\ ( ch -> th ) ) -> ( ( ph \/ ch ) -> ( ps \/ th ) ) ) $= ( wi wo orc imim2i olc jaao ) ABEABDFZCDECBKABDGHDKCDBIHJ $.
${
orim12d.1 $e |- ( ph -> ( ps -> ch ) ) $.
orim12d.2 $e |- ( ph -> ( th -> ta ) ) $.
orim12d $p |- ( ph -> ( ( ps \/ th ) -> ( ch \/ ta ) ) ) $= ( wi wo pm3.48 syl2anc ) ABCHDEHBDICEIHFGBCDEJK $.
$}
${
orim12da.1 $e |- ( ( ph /\ ps ) -> th ) $.
orim12da.2 $e |- ( ( ph /\ ch ) -> ta ) $.
orim12da.3 $e |- ( ph -> ( ps \/ ch ) ) $.
orim12da $p |- ( ph -> ( th \/ ta ) ) $= ( wo ex orim12d mpd ) ABCIDEIHABDCEABDFJACEGJKL $.
$}
${
orim1d.1 $e |- ( ph -> ( ps -> ch ) ) $.
orim1d $p |- ( ph -> ( ( ps \/ th ) -> ( ch \/ th ) ) ) $= ( idd orim12d ) ABCDDEADFG $.
orim2d $p |- ( ph -> ( ( th \/ ps ) -> ( th \/ ch ) ) ) $= ( idd orim12d ) ADDBCADFEG $.
$}
orim2 $p |- ( ( ps -> ch ) -> ( ( ph \/ ps ) -> ( ph \/ ch ) ) ) $= ( wi id orim2d ) BCDZBCAGEF $.
pm2.38 $p |- ( ( ps -> ch ) -> ( ( ps \/ ph ) -> ( ch \/ ph ) ) ) $= ( wi id orim1d ) BCDZBCAGEF $.
pm2.36 $p |- ( ( ps -> ch ) -> ( ( ph \/ ps ) -> ( ch \/ ph ) ) ) $= ( wo wi pm1.4 pm2.38 syl5 ) ABDBADBCECADABFABCGH $.
pm2.37 $p |- ( ( ps -> ch ) -> ( ( ps \/ ph ) -> ( ph \/ ch ) ) ) $= ( wi wo pm2.38 pm1.4 syl6 ) BCDBAECAEACEABCFCAGH $.
pm2.81 $p |- ( ( ps -> ( ch -> th ) ) -> ( ( ph \/ ps ) -> ( ( ph \/ ch ) -> ( ph \/ th ) ) ) ) $= ( wi wo orim2 pm2.76 syl6 ) BCDEZEABFAJFACFADFEABJGACDHI $.
pm2.8 $p |- ( ( ph \/ ps ) -> ( ( -. ps \/ ch ) -> ( ph \/ ch ) ) ) $= ( wo wn pm2.53 con1d orim1d ) ABDZBEACIABABFGH $.
pm2.73 $p |- ( ( ph -> ps ) -> ( ( ( ph \/ ps ) \/ ch ) -> ( ps \/ ch ) ) ) $= ( wi wo pm2.621 orim1d ) ABDABEBCABFG $.
pm2.74 $p |- ( ( ps -> ph ) -> ( ( ( ph \/ ps ) \/ ch ) -> ( ph \/ ch ) ) ) $= ( wi wo orel2 ax-1 ja orim1d ) BADABEZACBAJADBAFAJGHI $.
pm2.82 $p |- ( ( ( ph \/ ps ) \/ ch ) -> ( ( ( ph \/ -. ch ) \/ th ) -> ( ( ph \/ ps ) \/ th ) ) ) $= ( wo wn pm2.24 orim2d jao1i orim1d ) ABEZCEACFZEZKDKCMCLBACBGHIJ $.
pm4.39 $p |- ( ( ( ph <-> ch ) /\ ( ps <-> th ) ) -> ( ( ph \/ ps ) <-> ( ch \/ th ) ) ) $= ( wb wa simpl simpr orbi12d ) ACEZBDEZFACBDJKGJKHI $.
animorl $p |- ( ( ph /\ ps ) -> ( ph \/ ch ) ) $= ( wa simpl orcd ) ABDACABEF $.
animorr $p |- ( ( ph /\ ps ) -> ( ch \/ ps ) ) $= ( wa simpr olcd ) ABDBCABEF $.
animorlr $p |- ( ( ph /\ ps ) -> ( ch \/ ph ) ) $= ( wa simpl olcd ) ABDACABEF $.
animorrl $p |- ( ( ph /\ ps ) -> ( ps \/ ch ) ) $= ( wa simpr orcd ) ABDBCABEF $.
ianor $p |- ( -. ( ph /\ ps ) <-> ( -. ph \/ -. ps ) ) $= ( wa wn wi wo imnan pm4.62 bitr3i ) ABCDABDZEADJFABGABHI $.
anor $p |- ( ( ph /\ ps ) <-> -. ( -. ph \/ -. ps ) ) $= ( wa wn wo notnotb ianor xchbinx ) ABCZIDADBDEIFABGH $.
ioran $p |- ( -. ( ph \/ ps ) <-> ( -. ph /\ -. ps ) ) $= ( wn wi wa wo pm4.65 pm4.64 xchnxbi ) ACZBDJBCEABFABGABHI $.
pm4.52 $p |- ( ( ph /\ -. ps ) <-> -. ( -. ph \/ ps ) ) $= ( wn wa wi wo annim imor xchbinx ) ABCDABEACBFABGABHI $.
pm4.53 $p |- ( -. ( ph /\ -. ps ) <-> ( -. ph \/ ps ) ) $= ( wn wo wa pm4.52 con2bii bicomi ) ACBDZABCEZCJIABFGH $.
pm4.54 $p |- ( ( -. ph /\ ps ) <-> -. ( ph \/ -. ps ) ) $= ( wn wa wi wo df-an pm4.66 xchbinx ) ACZBDJBCZEAKFJBGABHI $.
pm4.55 $p |- ( -. ( -. ph /\ ps ) <-> ( ph \/ -. ps ) ) $= ( wn wo wa pm4.54 con2bii bicomi ) ABCDZACBEZCJIABFGH $.
pm4.56 $p |- ( ( -. ph /\ -. ps ) <-> -. ( ph \/ ps ) ) $= ( wo wn wa ioran bicomi ) ABCDADBDEABFG $.
oran $p |- ( ( ph \/ ps ) <-> -. ( -. ph /\ -. ps ) ) $= ( wn wa wo pm4.56 con2bii ) ACBCDABEABFG $.
pm4.57 $p |- ( -. ( -. ph /\ -. ps ) <-> ( ph \/ ps ) ) $= ( wo wn wa oran bicomi ) ABCADBDEDABFG $.
pm3.1 $p |- ( ( ph /\ ps ) -> -. ( -. ph \/ -. ps ) ) $= ( wa wn wo anor biimpi ) ABCADBDEDABFG $.
pm3.11 $p |- ( -. ( -. ph \/ -. ps ) -> ( ph /\ ps ) ) $= ( wa wn wo anor biimpri ) ABCADBDEDABFG $.
pm3.12 $p |- ( ( -. ph \/ -. ps ) \/ ( ph /\ ps ) ) $= ( wn wo wa pm3.11 orri ) ACBCDABEABFG $.
pm3.13 $p |- ( -. ( ph /\ ps ) -> ( -. ph \/ -. ps ) ) $= ( wn wo wa pm3.11 con1i ) ACBCDABEABFG $.
pm3.14 $p |- ( ( -. ph \/ -. ps ) -> -. ( ph /\ ps ) ) $= ( wa wn wo pm3.1 con2i ) ABCADBDEABFG $.
pm4.44 $p |- ( ph <-> ( ph \/ ( ph /\ ps ) ) ) $= ( wa wo orc id simpl jaoi impbii ) AAABCZDAJEAAJAFABGHI $.
pm4.45 $p |- ( ph <-> ( ph /\ ( ph \/ ps ) ) ) $= ( wo orc pm4.71i ) AABCABDE $.
orabs $p |- ( ph <-> ( ( ph \/ ps ) /\ ph ) ) $= ( wo orc pm4.71ri ) AABCABDE $.
oranabs $p |- ( ( ( ph \/ -. ps ) /\ ps ) <-> ( ph /\ ps ) ) $= ( wn wo biortn orcom bitr2di pm5.32ri ) BABCZDZABAIADJBAEIAFGH $.
pm5.61 $p |- ( ( ( ph \/ ps ) /\ -. ps ) <-> ( ph /\ -. ps ) ) $= ( wn wo orel2 orc impbid1 pm5.32ri ) BCZABDZAIJABAEABFGH $.
pm5.6 $p |- ( ( ( ph /\ -. ps ) -> ch ) <-> ( ph -> ( ps \/ ch ) ) ) $= ( wn wa wi wo impexp df-or imbi2i bitr4i ) ABDZECFALCFZFABCGZFALCHNMABCIJK $.
${
orcanai.1 $e |- ( ph -> ( ps \/ ch ) ) $.
orcanai $p |- ( ( ph /\ -. ps ) -> ch ) $= ( wn ord imp ) ABECABCDFG $.
$}
${
orsild.1 $e |- ( ph -> -. ( ps \/ ch ) ) $.
orsild $p |- ( ph -> -. ps ) $= ( wn wo wa ioran sylib simpld ) ABEZCEZABCFEKLGDBCHIJ $.
orsird $p |- ( ph -> -. ch ) $= ( wn wo wa ioran sylib simprd ) ABEZCEZABCFEKLGDBCHIJ $.
$}
pm4.79 $p |- ( ( ( ps -> ph ) \/ ( ch -> ph ) ) <-> ( ( ps /\ ch ) -> ph ) ) $= ( wi wo wa id jaoa wn simplim pm3.3 syl5 orrd impbii ) BADZCADZEBCFADZOBAPC OGPGHQOPOIBQPBAJBCAKLMN $.
pm5.53 $p |- ( ( ( ( ph \/ ps ) \/ ch ) -> th ) <-> ( ( ( ph -> th ) /\ ( ps -> th ) ) /\ ( ch -> th ) ) ) $= ( wo wi wa jaob bianbi ) ABEZCEDFJDFCDFADFBDFGJDCHADBHI $.
ordi $p |- ( ( ph \/ ( ps /\ ch ) ) <-> ( ( ph \/ ps ) /\ ( ph \/ ch ) ) ) $= ( wn wa wi wo jcab df-or anbi12i 3bitr4i ) ADZBCEZFLBFZLCFZEAMGABGZACGZELBC HAMIPNQOABIACIJK $.
ordir $p |- ( ( ( ph /\ ps ) \/ ch ) <-> ( ( ph \/ ch ) /\ ( ps \/ ch ) ) ) $= ( wa wo ordi orcom anbi12i 3bitr4i ) CABDZECAEZCBEZDJCEACEZBCEZDCABFJCGMKNL ACGBCGHI $.
andi $p |- ( ( ph /\ ( ps \/ ch ) ) <-> ( ( ph /\ ps ) \/ ( ph /\ ch ) ) ) $= ( wo wa orc olc jaodan anim2i jaoi impbii ) ABCDZEZABEZACEZDZABPCNOFONGHNMO BLABCFICLACBGIJK $.
andir $p |- ( ( ( ph \/ ps ) /\ ch ) <-> ( ( ph /\ ch ) \/ ( ps /\ ch ) ) ) $= ( wo wa andi ancom orbi12i 3bitr4i ) CABDZECAEZCBEZDJCEACEZBCEZDCABFJCGMKNL ACGBCGHI $.
orddi $p |- ( ( ( ph /\ ps ) \/ ( ch /\ th ) ) <-> ( ( ( ph \/ ch ) /\ ( ph \/ th ) ) /\ ( ( ps \/ ch ) /\ ( ps \/ th ) ) ) ) $= ( wa wo ordir ordi anbi12i bitri ) ABECDEZFAKFZBKFZEACFADFEZBCFBDFEZEABKGLN MOACDHBCDHIJ $.
anddi $p |- ( ( ( ph \/ ps ) /\ ( ch \/ th ) ) <-> ( ( ( ph /\ ch ) \/ ( ph /\ th ) ) \/ ( ( ps /\ ch ) \/ ( ps /\ th ) ) ) ) $= ( wo wa andir andi orbi12i bitri ) ABECDEZFAKFZBKFZEACFADFEZBCFBDFEZEABKGLN MOACDHBCDHIJ $.
pm5.17 $p |- ( ( ( ph \/ ps ) /\ -. ( ph /\ ps ) ) <-> ( ph <-> -. ps ) ) $= ( wn wb wi wa wo bicom dfbi2 orcom df-or bitr2i imnan anbi12i 3bitrri ) ABC ZDPADPAEZAPEZFABGZABFCZFAPHPAIQSRTSBAGQABJBAKLABMNO $.
pm5.15 $p |- ( ( ph <-> ps ) \/ ( ph <-> -. ps ) ) $= ( wb wn xor3 biimpi orri ) ABCZABDCZHDIABEFG $.
pm5.16 $p |- -. ( ( ph <-> ps ) /\ ( ph <-> -. ps ) ) $= ( wb wn wi wa pm5.18 biimpi imnan mpbi ) ABCZABDCZDZEKLFDKMABGHKLIJ $.
xor $p |- ( -. ( ph <-> ps ) <-> ( ( ph /\ -. ps ) \/ ( ps /\ -. ph ) ) ) $= ( wn wa wo wb wi iman anbi12i dfbi2 ioran 3bitr4ri con1bii ) ABCDZBACDZEZAB FZABGZBAGZDNCZOCZDQPCRTSUAABHBAHIABJNOKLM $.
nbi2 $p |- ( -. ( ph <-> ps ) <-> ( ( ph \/ ps ) /\ -. ( ph /\ ps ) ) ) $= ( wb wn wo wa xor3 pm5.17 bitr4i ) ABCDABDCABEABFDFABGABHI $.
xordi $p |- ( ( ph /\ -. ( ps <-> ch ) ) <-> -. ( ( ph /\ ps ) <-> ( ph /\ ch ) ) ) $= ( wb wn wa wi annim pm5.32 xchbinx ) ABCDZEFAKGABFACFDAKHABCIJ $.
pm5.54 $p |- ( ( ( ph /\ ps ) <-> ph ) \/ ( ( ph /\ ps ) <-> ps ) ) $= ( wa wb iba bicomd adantl pm5.21ni orri ) ABCZADZJBDJKBBKABAJBAEFZGLHI $.
pm5.62 $p |- ( ( ( ph /\ ps ) \/ -. ps ) <-> ( ph \/ -. ps ) ) $= ( wa wn wo exmid ordir mpbiran2 ) ABCBDZEAIEBIEBFABIGH $.
pm5.63 $p |- ( ( ph \/ ps ) <-> ( ph \/ ( -. ph /\ ps ) ) ) $= ( wn wa wo exmid ordi mpbiran bicomi ) AACZBDEZABEZKAJELAFAJBGHI $.
${
niabn.1 $e |- ph $.
niabn $p |- ( -. ps -> ( ( ch /\ ps ) <-> -. ph ) ) $= ( wa wn simpr pm2.24i pm5.21ni ) CBEBAFCBGABDHI $.
$}
${
ninba.1 $e |- ph $.
ninba $p |- ( -. ps -> ( -. ph <-> ( ch /\ ps ) ) ) $= ( wn wa niabn bicomd ) BECBFAEABCDGH $.
$}
pm4.43 $p |- ( ph <-> ( ( ph \/ ps ) /\ ( ph \/ -. ps ) ) ) $= ( wn wa wo pm3.24 biorfri ordi bitri ) AABBCZDZEABEAJEDKABFGABJHI $.
pm4.82 $p |- ( ( ( ph -> ps ) /\ ( ph -> -. ps ) ) <-> -. ph ) $= ( wi wn wa pm2.65 imp pm2.21 jca impbii ) ABCZABDZCZEADZKMNABFGNKMABHALHIJ $.
pm4.83 $p |- ( ( ( ph -> ps ) /\ ( -. ph -> ps ) ) <-> ps ) $= ( wn wo wi wa exmid a1bi jaob bitr2i ) BAACZDZBEABEKBEFLBAGHABKIJ $.
pclem6 $p |- ( ( ph <-> ( ps /\ -. ph ) ) -> -. ps ) $= ( wn wa wb ibar nbbn sylib con2i ) BABACZDZEZBJKELCBJFAKGHI $.
bigolden $p |- ( ( ( ph /\ ps ) <-> ph ) <-> ( ps <-> ( ph \/ ps ) ) ) $= ( wi wa wb wo pm4.71 pm4.72 bicom 3bitr3ri ) ABCAABDZEBABFEKAEABGABHAKIJ $.
pm5.71 $p |- ( ( ps -> -. ch ) -> ( ( ( ph \/ ps ) /\ ch ) <-> ( ph /\ ch ) ) ) $= ( wn wo wa wb orel2 orc impbid1 anbi1d pm2.21 pm5.32rd ja ) BCDZABEZCFACFGB DZPACQPABAHABIJKOCPACPAGLMN $.
pm5.75 $p |- ( ( ( ch -> -. ps ) /\ ( ph <-> ( ps \/ ch ) ) ) -> ( ( ph /\ -. ps ) <-> ch ) ) $= ( wo wb wn wa wi anbi1 biorf bicomd pm5.32ri bitrdi abai rbaib sylan9bbr ) ABCDZEZABFZGZCSGZCSHZCRTQSGUAAQSISQCSCQBCJKLMUACUBCSNOP $.
${
ecase2d.1 $e |- ( ph -> ps ) $.
ecase2d.2 $e |- ( ph -> -. ( ps /\ ch ) ) $.
ecase2d.3 $e |- ( ph -> -. ( ps /\ th ) ) $.
ecase2d.4 $e |- ( ph -> ( ta \/ ( ch \/ th ) ) ) $.
ecase2d $p |- ( ph -> ta ) $= ( wn mpnanrd wo ord mtord notnotrd ) AEAEJCDABCFGKABDFHKAECDLIMNO $.
$}
${
ecase3.1 $e |- ( ph -> ch ) $.
ecase3.2 $e |- ( ps -> ch ) $.
ecase3.3 $e |- ( -. ( ph \/ ps ) -> ch ) $.
ecase3 $p |- ch $= ( wo jaoi pm2.61i ) ABGCACBDEHFI $.
$}
${
ecase.1 $e |- ( -. ph -> ch ) $.
ecase.2 $e |- ( -. ps -> ch ) $.
ecase.3 $e |- ( ( ph /\ ps ) -> ch ) $.
ecase $p |- ch $= ( ex pm2.61nii ) ABCABCFGDEH $.
$}
${
ecase3d.1 $e |- ( ph -> ( ps -> th ) ) $.
ecase3d.2 $e |- ( ph -> ( ch -> th ) ) $.
ecase3d.3 $e |- ( ph -> ( -. ( ps \/ ch ) -> th ) ) $.
ecase3d $p |- ( ph -> th ) $= ( wo jaod pm2.61d ) ABCHDABDCEFIGJ $.
$}
${
ecased.1 $e |- ( ph -> ( -. ps -> th ) ) $.
ecased.2 $e |- ( ph -> ( -. ch -> th ) ) $.
ecased.3 $e |- ( ph -> ( ( ps /\ ch ) -> th ) ) $.
ecased $p |- ( ph -> th ) $= ( wn wo wa pm3.11 syl5 ecase3d ) ABHZCHZDEFNOIHBCJADBCKGLM $.
$}
${
ecase3ad.1 $e |- ( ph -> ( ps -> th ) ) $.
ecase3ad.2 $e |- ( ph -> ( ch -> th ) ) $.
ecase3ad.3 $e |- ( ph -> ( ( -. ps /\ -. ch ) -> th ) ) $.
ecase3ad $p |- ( ph -> th ) $= ( imp wn wa pm2.61ddan ) ABCDABDEHACDFHABICIJDGHK $.
$}
${
ccase.1 $e |- ( ( ph /\ ps ) -> ta ) $.
ccase.2 $e |- ( ( ch /\ ps ) -> ta ) $.
ccase.3 $e |- ( ( ph /\ th ) -> ta ) $.
ccase.4 $e |- ( ( ch /\ th ) -> ta ) $.
ccase $p |- ( ( ( ph \/ ch ) /\ ( ps \/ th ) ) -> ta ) $= ( wo jaoian jaodan ) ACJBEDABECFGKADECHIKL $.
$}
${
ccased.1 $e |- ( ph -> ( ( ps /\ ch ) -> et ) ) $.
ccased.2 $e |- ( ph -> ( ( th /\ ch ) -> et ) ) $.
ccased.3 $e |- ( ph -> ( ( ps /\ ta ) -> et ) ) $.
ccased.4 $e |- ( ph -> ( ( th /\ ta ) -> et ) ) $.
ccased $p |- ( ph -> ( ( ( ps \/ th ) /\ ( ch \/ ta ) ) -> et ) ) $= ( wo wa wi com12 ccase ) BDKCEKLAFBCDEAFMABCLFGNADCLFHNABELFINADELFJNON $.
$}
${
ccase2.1 $e |- ( ( ph /\ ps ) -> ta ) $.
ccase2.2 $e |- ( ch -> ta ) $.
ccase2.3 $e |- ( th -> ta ) $.
ccase2 $p |- ( ( ( ph \/ ch ) /\ ( ps \/ th ) ) -> ta ) $= ( adantr adantl ccase ) ABCDEFCEBGIDEAHJDECHJK $.
$}
${
4cases.1 $e |- ( ( ph /\ ps ) -> ch ) $.
4cases.2 $e |- ( ( ph /\ -. ps ) -> ch ) $.
4cases.3 $e |- ( ( -. ph /\ ps ) -> ch ) $.
4cases.4 $e |- ( ( -. ph /\ -. ps ) -> ch ) $.
4cases $p |- ch $= ( pm2.61ian wn pm2.61i ) BCABCDFHABICEGHJ $.
$}
${
4casesdan.1 $e |- ( ( ph /\ ( ps /\ ch ) ) -> th ) $.
4casesdan.2 $e |- ( ( ph /\ ( ps /\ -. ch ) ) -> th ) $.
4casesdan.3 $e |- ( ( ph /\ ( -. ps /\ ch ) ) -> th ) $.
4casesdan.4 $e |- ( ( ph /\ ( -. ps /\ -. ch ) ) -> th ) $.
4casesdan $p |- ( ph -> th ) $= ( wi wa expcom wn 4cases ) BCADIABCJDEKABCLZJDFKABLZCJDGKAONJDHKM $.
$}
${
cases.1 $e |- ( ph -> ( ps <-> ch ) ) $.
cases.2 $e |- ( -. ph -> ( ps <-> th ) ) $.
cases $p |- ( ps <-> ( ( ph /\ ch ) \/ ( -. ph /\ th ) ) ) $= ( wn wo wa exmid biantrur andir pm5.32i orbi12i 3bitri ) BAAGZHZBIABIZPBI ZHACIZPDIZHQBAJKAPBLRTSUAABCEMPBDFMNO $.
$}
dedlem0a $p |- ( ph -> ( ps <-> ( ( ch -> ph ) -> ( ps /\ ph ) ) ) ) $= ( wa wi iba wb biimt jarri bitrd ) ABBADZCAEZKEZABFCAKMGLKHIJ $.
dedlem0b $p |- ( -. ph -> ( ps <-> ( ( ps -> ph ) -> ( ch /\ ph ) ) ) ) $= ( wn wi wa pm2.21 imim2d com23 simpr imim12i con1d com12 impbid ) ADZBBAEZC AFZEZOPBQOAQBAQGHIROBRBABDPQABAGCAJKLMN $.
dedlema $p |- ( ph -> ( ps <-> ( ( ps /\ ph ) \/ ( ch /\ -. ph ) ) ) ) $= ( wa wn wo orc expcom wi simpl a1i pm2.24 adantld jaod impbid ) ABBADZCAEZD ZFZBASPRGHAPBRPBIABAJKAQBCABLMNO $.
dedlemb $p |- ( -. ph -> ( ch <-> ( ( ps /\ ph ) \/ ( ch /\ -. ph ) ) ) ) $= ( wn wa wo olc expcom pm2.21 adantld wi simpl a1i jaod impbid ) ADZCBAEZCPE ZFZCPSRQGHPQCRPACBACIJRCKPCPLMNO $.
cases2 $p |- ( ( ( ph /\ ps ) \/ ( -. ph /\ ch ) ) <-> ( ( ph -> ps ) /\ ( -. ph -> ch ) ) ) $= ( wa wn wo wi pm4.83 dedlema pm5.74i dedlemb anbi12i ancom orbi12i 3bitr4ri ) ABADZCAEZDZFZGZQSGZDSABGZQCGZDABDZQCDZFASHUBTUCUAABSABCIJQCSABCKJLUDPUERA BMQCMNO $.
cases2ALT $p |- ( ( ( ph /\ ps ) \/ ( -. ph /\ ch ) ) <-> ( ( ph -> ps ) /\ ( -. ph -> ch ) ) ) $= ( wa wn wo wi pm3.4 pm2.24 adantr pm2.21 jaoi pm2.27 imdistani orcd adantrr jca olcd adantrl pm2.61ian impbii ) ABDZAEZCDZFZABGZUCCGZDZUBUHUDUBUFUGABHA UGBACIJQUDUFUGUCUFCABKJUCCHQLAUHUEAUFUEUGAUFDUBUDAUFBABMNOPUCUGUEUFUCUGDUDU BUCUGCUCCMNRSTUA $.
dfbi3 $p |- ( ( ph <-> ps ) <-> ( ( ph /\ ps ) \/ ( -. ph /\ -. ps ) ) ) $= ( wi wa wn wb wo con34b anbi2i dfbi2 cases2 3bitr4i ) ABCZBACZDMAEZBEZCZDAB FABDOPDGNQMBAHIABJABPKL $.
pm5.24 $p |- ( -. ( ( ph /\ ps ) \/ ( -. ph /\ -. ps ) ) <-> ( ( ph /\ -. ps ) \/ ( ps /\ -. ph ) ) ) $= ( wb wn wa wo xor dfbi3 xchnxbi ) ABCABDZEBADZEFABEKJEFABGABHI $.
4exmid $p |- ( ( ( ph /\ ps ) \/ ( -. ph /\ -. ps ) ) \/ ( ( ph /\ -. ps ) \/ ( ps /\ -. ph ) ) ) $= ( wa wn wo pm5.24 biimpi orri ) ABCADZBDZCEZAJCBICEZKDLABFGH $.
consensus $p |- ( ( ( ( ph /\ ps ) \/ ( -. ph /\ ch ) ) \/ ( ps /\ ch ) ) <-> ( ( ph /\ ps ) \/ ( -. ph /\ ch ) ) ) $= ( wa wn wo id orc adantrr olc adantrl pm2.61ian jaoi impbii ) ABDZAEZCDZFZB CDZFRRRSRGASRABRCOQHIPCRBQOJKLMRSHN $.
pm4.42 $p |- ( ph <-> ( ( ph /\ ps ) \/ ( ph /\ -. ps ) ) ) $= ( wa wn wo wb dedlema dedlemb pm2.61i ) BAABCABDCEFBAAGBAAHI $.
${
prlem1.1 $e |- ( ph -> ( et <-> ch ) ) $.
prlem1.2 $e |- ( ps -> -. th ) $.
prlem1 $p |- ( ph -> ( ps -> ( ( ( ps /\ ch ) \/ ( th /\ ta ) ) -> et ) ) ) $= ( wa wo wi biimprd adantld pm2.21d adantrd jaao ex ) ABBCIZDEIZJFKARFBSAC FBAFCGLMBDFEBDFHNOPQ $.
$}
prlem2 $p |- ( ( ( ph /\ ps ) \/ ( ch /\ th ) ) <-> ( ( ph \/ ch ) /\ ( ( ph /\ ps ) \/ ( ch /\ th ) ) ) ) $= ( wa wo simpl orim12i pm4.71ri ) ABEZCDEZFACFJAKCABGCDGHI $.
${
oplem1.1 $e |- ( ph -> ( ps \/ ch ) ) $.
oplem1.2 $e |- ( ph -> ( th \/ ta ) ) $.
oplem1.3 $e |- ( ps <-> th ) $.
oplem1.4 $e |- ( ch -> ( th <-> ta ) ) $.
oplem1 $p |- ( ph -> ps ) $= ( wn wa notbii ord biimtrrid jcad biimpar syl6 pm2.18d sylibr ) ADBADADJZ CEKDATCETBJACBDHLABCFMNADEGMOCDEIPQRHS $.
$}
dn1 $p |- ( -. ( -. ( -. ( ph \/ ps ) \/ ch ) \/ -. ( ph \/ -. ( -. ch \/ -. ( ch \/ th ) ) ) ) <-> ch ) $= ( wo wn wa pm2.45 imnan mpbi biorfri orcom ordir 3bitri pm4.45 bitri orbi2i wi anor anbi2i 3bitrri ) CABEFZCEZACEZGZUCACFCDEZFEFZEZGUCFUHFEFCCUBAGZEUIC EUEUICUBAFRUIFABHUBAIJKCUILUBACMNUDUHUCCUGACCUFGUGCDOCUFSPQTUCUHSUA $.
bianir $p |- ( ( ph /\ ( ps <-> ph ) ) -> ps ) $= ( wb biimpr impcom ) BACABBADE $.
${
jaoi2.1 $e |- ( ( ph \/ ( -. ph /\ ch ) ) -> ps ) $.
jaoi2 $p |- ( ( ph \/ ch ) -> ps ) $= ( wo wn wa pm5.63 sylbi ) ACEAAFCGEBACHDI $.
$}
${
jaoi3.1 $e |- ( ph -> ps ) $.
jaoi3.2 $e |- ( ( -. ph /\ ch ) -> ps ) $.
jaoi3 $p |- ( ( ph \/ ch ) -> ps ) $= ( wn wa jaoi jaoi2 ) ABCABAFCGDEHI $.
$}
ornld $p |- ( ph -> ( ( ( ph -> ( th \/ ta ) ) /\ -. th ) -> ta ) ) $= ( wo wi wn wa pm3.35 ord expimpd ) AABCDZEZBFCALGBCAKHIJ $.
$c , $.
$c if- $.
wif $a wff if- ( ph , ps , ch ) $.
df-ifp $a |- ( if- ( ph , ps , ch ) <-> ( ( ph /\ ps ) \/ ( -. ph /\ ch ) ) ) $.
dfifp2 $p |- ( if- ( ph , ps , ch ) <-> ( ( ph -> ps ) /\ ( -. ph -> ch ) ) ) $= ( wif wa wn wo wi df-ifp cases2 bitri ) ABCDABEAFZCEGABHLCHEABCIABCJK $.
dfifp3 $p |- ( if- ( ph , ps , ch ) <-> ( ( ph -> ps ) /\ ( ph \/ ch ) ) ) $= ( wif wi wn wa wo dfifp2 pm4.64 anbi2i bitri ) ABCDABEZAFCEZGMACHZGABCINOMA CJKL $.
dfifp4 $p |- ( if- ( ph , ps , ch ) <-> ( ( -. ph \/ ps ) /\ ( ph \/ ch ) ) ) $= ( wif wi wo wn dfifp3 imor bianbi ) ABCDABEACFAGBFABCHABIJ $.
dfifp5 $p |- ( if- ( ph , ps , ch ) <-> ( ( -. ph \/ ps ) /\ ( -. ph -> ch ) ) ) $= ( wif wi wn wo dfifp2 imor bianbi ) ABCDABEAFZCEKBGABCHABIJ $.
dfifp6 $p |- ( if- ( ph , ps , ch ) <-> ( ( ph /\ ps ) \/ -. ( ch -> ph ) ) ) $= ( wif wa wn wo wi df-ifp ancom annim bitri orbi2i ) ABCDABEZAFZCEZGNCAHFZGA BCIPQNPCOEQOCJCAKLML $.
dfifp7 $p |- ( if- ( ph , ps , ch ) <-> ( ( ch -> ph ) -> ( ph /\ ps ) ) ) $= ( wa wi wn wo wif orcom dfifp6 imor 3bitr4i ) ABDZCAEZFZGOMGABCHNMEMOIABCJN MKL $.
ifpdfbi $p |- ( ( ph <-> ps ) <-> if- ( ph , ps , -. ps ) ) $= ( wb wa wn wo wif dfbi3 df-ifp bitr4i ) ABCABDAEBEZDFABKGABHABKIJ $.
ifpdfbiOLD $p |- ( ( ph <-> ps ) <-> if- ( ph , ps , -. ps ) ) $= ( wi wa wn wb wif con34b anbi2i dfbi2 dfifp2 3bitr4i ) ABCZBACZDMAEBEZCZDAB FABOGNPMBAHIABJABOKL $.
anifp $p |- ( ( ps /\ ch ) -> if- ( ph , ps , ch ) ) $= ( wa wn wo wif olc anim12i dfifp4 sylibr ) BCDAEZBFZACFZDABCGBMCNBLHCAHIABC JK $.
ifpor $p |- ( if- ( ph , ps , ch ) -> ( ps \/ ch ) ) $= ( wif wa wn wo df-ifp simpr orim12i sylbi ) ABCDABEZAFZCEZGBCGABCHLBNCABIMC IJK $.
ifpn $p |- ( if- ( ph , ps , ch ) <-> if- ( -. ph , ch , ps ) ) $= ( wn wo wi wa wif ancom dfifp5 dfifp3 3bitr4i ) ADZBEZMCFZGONGABCHMCBHNOIAB CJMCBKL $.
ifptru $p |- ( ph -> ( if- ( ph , ps , ch ) <-> ps ) ) $= ( wi wif biimt wo wa orc biantrud dfifp3 bitr4di bitr2d ) ABABDZABCEZABFANN ACGZHOAPNACIJABCKLM $.
ifpfal $p |- ( -. ph -> ( if- ( ph , ps , ch ) <-> ch ) ) $= ( wif wn ifpn ifptru bitrid ) ABCDAEZCBDICABCFICBGH $.
ifpid $p |- ( if- ( ph , ps , ps ) <-> ps ) $= ( wif wb ifptru ifpfal pm2.61i ) AABBCBDABBEABBFG $.
${
casesifp.1 $e |- ( ph -> ( ps <-> ch ) ) $.
casesifp.2 $e |- ( -. ph -> ( ps <-> th ) ) $.
casesifp $p |- ( ps <-> if- ( ph , ch , th ) ) $= ( wa wn wo wif cases df-ifp bitr4i ) BACGAHDGIACDJABCDEFKACDLM $.
$}
${
ifpbi123d.1 $e |- ( ph -> ( ps <-> ta ) ) $.
ifpbi123d.2 $e |- ( ph -> ( ch <-> et ) ) $.
ifpbi123d.3 $e |- ( ph -> ( th <-> ze ) ) $.
ifpbi123d $p |- ( ph -> ( if- ( ps , ch , th ) <-> if- ( ta , et , ze ) ) ) $= ( wi wo wa wif imbi12d orbi12d anbi12d dfifp3 3bitr4g ) ABCKZBDLZMEFKZEGL ZMBCDNEFGNATUBUAUCABECFHIOABEDGHJPQBCDREFGRS $.
$}
${
ifpbi23d.1 $e |- ( ph -> ( ch <-> et ) ) $.
ifpbi23d.2 $e |- ( ph -> ( th <-> ze ) ) $.
ifpbi23d $p |- ( ph -> ( if- ( ps , ch , th ) <-> if- ( ps , et , ze ) ) ) $= ( biidd ifpbi123d ) ABCDBEFABIGHJ $.
$}
${
ifpimpda.1 $e |- ( ( ph /\ ps ) -> ch ) $.
ifpimpda.2 $e |- ( ( ph /\ -. ps ) -> th ) $.
ifpimpda $p |- ( ph -> if- ( ps , ch , th ) ) $= ( wi wn wif ex dfifp2 sylanbrc ) ABCGBHZDGBCDIABCEJAMDFJBCDKL $.
$}
${
1fpid3.1 $e |- ( ( ph /\ ps ) -> ch ) $.
1fpid3 $p |- ( if- ( ph , ps , ch ) -> ch ) $= ( wif wa wn wo df-ifp simpr jaoi sylbi ) ABCEABFZAGZCFZHCABCIMCODNCJKL $.
$}
${
elimh.1 $e |- ( ( if- ( ch , ph , ps ) <-> ph ) -> ( ta <-> ch ) ) $.
elimh.2 $e |- ( ( if- ( ch , ph , ps ) <-> ps ) -> ( ta <-> th ) ) $.
elimh.3 $e |- th $.
elimh $p |- ta $= ( wif wb ifptru syl ibir wn ifpfal mpbiri pm2.61i ) CECECCABIZAJECJCABKFL MCNZEDHSRBJEDJCABOGLPQ $.
$}
${
dedt.1 $e |- ( ( if- ( ch , ph , ps ) <-> ph ) -> ( ta <-> th ) ) $.
dedt.2 $e |- ta $.
dedt $p |- ( ch -> th ) $= ( wif wb ifptru mpbii syl ) CCABHAIZDCABJMEDGFKL $.
$}
con3ALT $p |- ( ( ph -> ps ) -> ( -. ps -> -. ph ) ) $= ( wi wn wif wb id notbid imbi1d imbi2 elimh con3i dedt ) BAABCZBDZADZCNBAEZ DZPCQBFZROPSQBSGHIAQBANAACAQCQBAJQAAJAGKLM $.
w3o $a wff ( ph \/ ps \/ ch ) $.
w3a $a wff ( ph /\ ps /\ ch ) $.
df-3or $a |- ( ( ph \/ ps \/ ch ) <-> ( ( ph \/ ps ) \/ ch ) ) $.
df-3an $a |- ( ( ph /\ ps /\ ch ) <-> ( ( ph /\ ps ) /\ ch ) ) $.
3orass $p |- ( ( ph \/ ps \/ ch ) <-> ( ph \/ ( ps \/ ch ) ) ) $= ( w3o wo df-3or orass bitri ) ABCDABECEABCEEABCFABCGH $.
3orel1 $p |- ( -. ph -> ( ( ph \/ ps \/ ch ) -> ( ps \/ ch ) ) ) $= ( w3o wo wn 3orass orel1 biimtrid ) ABCDABCEZEAFJABCGAJHI $.
3orrot $p |- ( ( ph \/ ps \/ ch ) <-> ( ps \/ ch \/ ph ) ) $= ( wo w3o orcom 3orass df-3or 3bitr4i ) ABCDZDJADABCEBCAEAJFABCGBCAHI $.
3orcoma $p |- ( ( ph \/ ps \/ ch ) <-> ( ps \/ ph \/ ch ) ) $= ( wo w3o or12 3orass 3bitr4i ) ABCDDBACDDABCEBACEABCFABCGBACGH $.
3orcomb $p |- ( ( ph \/ ps \/ ch ) <-> ( ph \/ ch \/ ps ) ) $= ( w3o 3orcoma 3orrot bitri ) ABCDBACDACBDABCEBACFG $.
3anass $p |- ( ( ph /\ ps /\ ch ) <-> ( ph /\ ( ps /\ ch ) ) ) $= ( w3a wa df-3an anass bitri ) ABCDABECEABCEEABCFABCGH $.
3anan12 $p |- ( ( ph /\ ps /\ ch ) <-> ( ps /\ ( ph /\ ch ) ) ) $= ( w3a wa 3anass an12 bitri ) ABCDABCEEBACEEABCFABCGH $.
3anan32 $p |- ( ( ph /\ ps /\ ch ) <-> ( ( ph /\ ch ) /\ ps ) ) $= ( w3a wa 3anan12 biancomi ) ABCDACEBABCFG $.
3anan32OLD $p |- ( ( ph /\ ps /\ ch ) <-> ( ( ph /\ ch ) /\ ps ) ) $= ( w3a wa df-3an an32 bitri ) ABCDABECEACEBEABCFABCGH $.
3ancoma $p |- ( ( ph /\ ps /\ ch ) <-> ( ps /\ ph /\ ch ) ) $= ( w3a wa 3anan12 3anass bitr4i ) ABCDBACEEBACDABCFBACGH $.
3ancomb $p |- ( ( ph /\ ps /\ ch ) <-> ( ph /\ ch /\ ps ) ) $= ( w3a wa df-3an 3anan32 bitr4i ) ABCDABECEACBDABCFACBGH $.
3anrot $p |- ( ( ph /\ ps /\ ch ) <-> ( ps /\ ch /\ ph ) ) $= ( w3a 3ancoma 3ancomb bitri ) ABCDBACDBCADABCEBACFG $.
3anrev $p |- ( ( ph /\ ps /\ ch ) <-> ( ch /\ ps /\ ph ) ) $= ( w3a 3ancoma 3anrot bitr4i ) ABCDBACDCBADABCECBAFG $.
anandi3 $p |- ( ( ph /\ ps /\ ch ) <-> ( ( ph /\ ps ) /\ ( ph /\ ch ) ) ) $= ( w3a wa 3anass anandi bitri ) ABCDABCEEABEACEEABCFABCGH $.
anandi3r $p |- ( ( ph /\ ps /\ ch ) <-> ( ( ph /\ ps ) /\ ( ch /\ ps ) ) ) $= ( w3a wa 3anan32 anandir bitri ) ABCDACEBEABECBEEABCFACBGH $.
3anidm $p |- ( ( ph /\ ph /\ ph ) <-> ph ) $= ( w3a wa df-3an anabs1 anidm 3bitri ) AAABAACZACHAAAADAAEAFG $.
3an4anass $p |- ( ( ( ph /\ ps /\ ch ) /\ th ) <-> ( ( ph /\ ps ) /\ ( ch /\ th ) ) ) $= ( w3a wa df-3an anbi1i anass bitri ) ABCEZDFABFZCFZDFLCDFFKMDABCGHLCDIJ $.
3ioran $p |- ( -. ( ph \/ ps \/ ch ) <-> ( -. ph /\ -. ps /\ -. ch ) ) $= ( wo wn wa w3o w3a ioran anbi1i df-3or xchnxbir df-3an 3bitr4i ) ABDZEZCEZF ZAEZBEZFZQFABCGZESTQHPUAQABIJOCDRUBOCIABCKLSTQMN $.
3ianor $p |- ( -. ( ph /\ ps /\ ch ) <-> ( -. ph \/ -. ps \/ -. ch ) ) $= ( wa wn wo w3a w3o ianor orbi1i df-3an xchnxbir df-3or 3bitr4i ) ABDZEZCEZF ZAEZBEZFZQFABCGZESTQHPUAQABIJOCDRUBOCIABCKLSTQMN $.
3anor $p |- ( ( ph /\ ps /\ ch ) <-> -. ( -. ph \/ -. ps \/ -. ch ) ) $= ( wn w3o w3a 3ianor con1bii bicomi ) ADBDCDEZDABCFZKJABCGHI $.
3oran $p |- ( ( ph \/ ps \/ ch ) <-> -. ( -. ph /\ -. ps /\ -. ch ) ) $= ( wn w3a w3o 3ioran con1bii bicomi ) ADBDCDEZDABCFZKJABCGHI $.
${
3impa.1 $e |- ( ( ( ph /\ ps ) /\ ch ) -> th ) $.
3impa $p |- ( ( ph /\ ps /\ ch ) -> th ) $= ( w3a wa df-3an sylbi ) ABCFABGCGDABCHEI $.
$}
${
3imp.1 $e |- ( ph -> ( ps -> ( ch -> th ) ) ) $.
3imp $p |- ( ( ph /\ ps /\ ch ) -> th ) $= ( imp31 3impa ) ABCDABCDEFG $.
3imp31 $p |- ( ( ch /\ ps /\ ph ) -> th ) $= ( com13 3imp ) CBADABCDEFG $.
3imp231 $p |- ( ( ps /\ ch /\ ph ) -> th ) $= ( com3l 3imp ) BCADABCDEFG $.
3imp21 $p |- ( ( ps /\ ph /\ ch ) -> th ) $= ( com13 3imp231 ) CBADABCDEFG $.
$}
${
3impb.1 $e |- ( ( ph /\ ( ps /\ ch ) ) -> th ) $.
3impb $p |- ( ( ph /\ ps /\ ch ) -> th ) $= ( exp32 3imp ) ABCDABCDEFG $.
$}
${
bi23imp13.1 $e |- ( ph -> ( ps <-> ( ch -> th ) ) ) $.
bi23imp13 $p |- ( ( ph /\ ps /\ ch ) -> th ) $= ( wi biimpd 3imp ) ABCDABCDFEGH $.
$}
${
3impib.1 $e |- ( ph -> ( ( ps /\ ch ) -> th ) ) $.
3impib $p |- ( ( ph /\ ps /\ ch ) -> th ) $= ( expd 3imp ) ABCDABCDEFG $.
$}
${
3impia.1 $e |- ( ( ph /\ ps ) -> ( ch -> th ) ) $.
3impia $p |- ( ( ph /\ ps /\ ch ) -> th ) $= ( expimpd 3impib ) ABCDABCDEFG $.
$}
${
3exp.1 $e |- ( ( ph /\ ps /\ ch ) -> th ) $.
3expa $p |- ( ( ( ph /\ ps ) /\ ch ) -> th ) $= ( wa w3a df-3an sylbir ) ABFCFABCGDABCHEI $.
3exp $p |- ( ph -> ( ps -> ( ch -> th ) ) ) $= ( 3expa exp31 ) ABCDABCDEFG $.
3expb $p |- ( ( ph /\ ( ps /\ ch ) ) -> th ) $= ( 3exp imp32 ) ABCDABCDEFG $.
3expia $p |- ( ( ph /\ ps ) -> ( ch -> th ) ) $= ( 3expb expr ) ABCDABCDEFG $.
3expib $p |- ( ph -> ( ( ps /\ ch ) -> th ) ) $= ( 3exp impd ) ABCDABCDEFG $.
3com12 $p |- ( ( ps /\ ph /\ ch ) -> th ) $= ( 3exp 3imp21 ) ABCDABCDEFG $.
3com13 $p |- ( ( ch /\ ps /\ ph ) -> th ) $= ( 3exp 3imp31 ) ABCDABCDEFG $.
3comr $p |- ( ( ch /\ ph /\ ps ) -> th ) $= ( 3com12 3com13 ) BACDABCDEFG $.
3com23 $p |- ( ( ph /\ ch /\ ps ) -> th ) $= ( 3comr 3com12 ) CABDABCDEFG $.
3coml $p |- ( ( ps /\ ch /\ ph ) -> th ) $= ( 3com23 3com13 ) ACBDABCDEFG $.
$}
${
3jca.1 $e |- ( ph -> ps ) $.
3jca.2 $e |- ( ph -> ch ) $.
3jca.3 $e |- ( ph -> th ) $.
3jca $p |- ( ph -> ( ps /\ ch /\ th ) ) $= ( wa w3a jca31 df-3an sylibr ) ABCHDHBCDIABCDEFGJBCDKL $.
$}
${
3jcad.1 $e |- ( ph -> ( ps -> ch ) ) $.
3jcad.2 $e |- ( ph -> ( ps -> th ) ) $.
3jcad.3 $e |- ( ph -> ( ps -> ta ) ) $.
3jcad $p |- ( ph -> ( ps -> ( ch /\ th /\ ta ) ) ) $= ( w3a wa imp 3jca ex ) ABCDEIABJCDEABCFKABDGKABEHKLM $.
$}
${
3adant.1 $e |- ( ( ph /\ ps ) -> ch ) $.
3adant1 $p |- ( ( th /\ ph /\ ps ) -> ch ) $= ( adantll 3impa ) DABCABCDEFG $.
3adant2 $p |- ( ( ph /\ th /\ ps ) -> ch ) $= ( adantlr 3impa ) ADBCABCDEFG $.
3adant3 $p |- ( ( ph /\ ps /\ th ) -> ch ) $= ( adantrr 3impb ) ABDCABCDEFG $.
$}
${
3ad2ant.1 $e |- ( ph -> ch ) $.
3ad2ant1 $p |- ( ( ph /\ ps /\ th ) -> ch ) $= ( adantr 3adant2 ) ADCBACDEFG $.
3ad2ant2 $p |- ( ( ps /\ ph /\ th ) -> ch ) $= ( adantr 3adant1 ) ADCBACDEFG $.
3ad2ant3 $p |- ( ( ps /\ th /\ ph ) -> ch ) $= ( adantl 3adant1 ) DACBACDEFG $.
$}
simp1 $p |- ( ( ph /\ ps /\ ch ) -> ph ) $= ( id 3ad2ant1 ) ABACADE $.
simp2 $p |- ( ( ph /\ ps /\ ch ) -> ps ) $= ( id 3ad2ant2 ) BABCBDE $.
simp3 $p |- ( ( ph /\ ps /\ ch ) -> ch ) $= ( id 3ad2ant3 ) CACBCDE $.
${
3simp1i.1 $e |- ( ph /\ ps /\ ch ) $.
simp1i $p |- ph $= ( w3a simp1 ax-mp ) ABCEADABCFG $.
simp2i $p |- ps $= ( w3a simp2 ax-mp ) ABCEBDABCFG $.
simp3i $p |- ch $= ( w3a simp3 ax-mp ) ABCECDABCFG $.
$}
${
3simp1d.1 $e |- ( ph -> ( ps /\ ch /\ th ) ) $.
simp1d $p |- ( ph -> ps ) $= ( w3a simp1 syl ) ABCDFBEBCDGH $.
simp2d $p |- ( ph -> ch ) $= ( w3a simp2 syl ) ABCDFCEBCDGH $.
simp3d $p |- ( ph -> th ) $= ( w3a simp3 syl ) ABCDFDEBCDGH $.
$}
${
3simp1bi.1 $e |- ( ph <-> ( ps /\ ch /\ th ) ) $.
simp1bi $p |- ( ph -> ps ) $= ( w3a biimpi simp1d ) ABCDABCDFEGH $.
simp2bi $p |- ( ph -> ch ) $= ( w3a biimpi simp2d ) ABCDABCDFEGH $.
simp3bi $p |- ( ph -> th ) $= ( w3a biimpi simp3d ) ABCDABCDFEGH $.
$}
3simpa $p |- ( ( ph /\ ps /\ ch ) -> ( ph /\ ps ) ) $= ( wa id 3adant3 ) ABABDZCGEF $.
3simpb $p |- ( ( ph /\ ps /\ ch ) -> ( ph /\ ch ) ) $= ( wa id 3adant2 ) ACACDZBGEF $.
3simpc $p |- ( ( ph /\ ps /\ ch ) -> ( ps /\ ch ) ) $= ( wa id 3adant1 ) BCBCDZAGEF $.
${
3anim123i.1 $e |- ( ph -> ps ) $.
3anim123i.2 $e |- ( ch -> th ) $.
3anim123i.3 $e |- ( ta -> et ) $.
3anim123i $p |- ( ( ph /\ ch /\ ta ) -> ( ps /\ th /\ et ) ) $= ( w3a 3ad2ant1 3ad2ant2 3ad2ant3 3jca ) ACEJBDFACBEGKCADEHLEAFCIMN $.
$}
${
3animi.1 $e |- ( ph -> ps ) $.
3anim1i $p |- ( ( ph /\ ch /\ th ) -> ( ps /\ ch /\ th ) ) $= ( id 3anim123i ) ABCCDDECFDFG $.
3anim2i $p |- ( ( ch /\ ph /\ th ) -> ( ch /\ ps /\ th ) ) $= ( id 3anim123i ) CCABDDCFEDFG $.
3anim3i $p |- ( ( ch /\ th /\ ph ) -> ( ch /\ th /\ ps ) ) $= ( id 3anim123i ) CCDDABCFDFEG $.
$}
${
bi3.1 $e |- ( ph <-> ps ) $.
bi3.2 $e |- ( ch <-> th ) $.
bi3.3 $e |- ( ta <-> et ) $.
3anbi123i $p |- ( ( ph /\ ch /\ ta ) <-> ( ps /\ th /\ et ) ) $= ( wa w3a anbi12i df-3an 3bitr4i ) ACJZEJBDJZFJACEKBDFKOPEFABCDGHLILACEMBD FMN $.
3orbi123i $p |- ( ( ph \/ ch \/ ta ) <-> ( ps \/ th \/ et ) ) $= ( wo w3o orbi12i df-3or 3bitr4i ) ACJZEJBDJZFJACEKBDFKOPEFABCDGHLILACEMBD FMN $.
$}
${
3anbi1i.1 $e |- ( ph <-> ps ) $.
3anbi1i $p |- ( ( ph /\ ch /\ th ) <-> ( ps /\ ch /\ th ) ) $= ( biid 3anbi123i ) ABCCDDECFDFG $.
3anbi2i $p |- ( ( ch /\ ph /\ th ) <-> ( ch /\ ps /\ th ) ) $= ( biid 3anbi123i ) CCABDDCFEDFG $.
3anbi3i $p |- ( ( ch /\ th /\ ph ) <-> ( ch /\ th /\ ps ) ) $= ( biid 3anbi123i ) CCDDABCFDFEG $.
$}
${
syl3an.1 $e |- ( ph -> ps ) $.
syl3an.2 $e |- ( ch -> th ) $.
syl3an.3 $e |- ( ta -> et ) $.
syl3an.4 $e |- ( ( ps /\ th /\ et ) -> ze ) $.
syl3an $p |- ( ( ph /\ ch /\ ta ) -> ze ) $= ( w3a 3anim123i syl ) ACELBDFLGABCDEFHIJMKN $.
$}
${
syl3an12.1 $e |- ( ph -> ps ) $.
syl3an12.2 $e |- ( ch -> th ) $.
syl3an12.s $e |- ( ( ps /\ th /\ ta ) -> et ) $.
syl3an12 $p |- ( ( ph /\ ch /\ ta ) -> et ) $= ( id syl3an ) ABCDEEFGHEJIK $.
$}
${
syl3anb.1 $e |- ( ph <-> ps ) $.
syl3anb.2 $e |- ( ch <-> th ) $.
syl3anb.3 $e |- ( ta <-> et ) $.
syl3anb.4 $e |- ( ( ps /\ th /\ et ) -> ze ) $.
syl3anb $p |- ( ( ph /\ ch /\ ta ) -> ze ) $= ( w3a 3anbi123i sylbi ) ACELBDFLGABCDEFHIJMKN $.
$}
${
syl3anbr.1 $e |- ( ps <-> ph ) $.
syl3anbr.2 $e |- ( th <-> ch ) $.
syl3anbr.3 $e |- ( et <-> ta ) $.
syl3anbr.4 $e |- ( ( ps /\ th /\ et ) -> ze ) $.
syl3anbr $p |- ( ( ph /\ ch /\ ta ) -> ze ) $= ( bicomi syl3anb ) ABCDEFGBAHLDCILFEJLKM $.
$}
${
syl3an1.1 $e |- ( ph -> ps ) $.
syl3an1.2 $e |- ( ( ps /\ ch /\ th ) -> ta ) $.
syl3an1 $p |- ( ( ph /\ ch /\ th ) -> ta ) $= ( w3a 3anim1i syl ) ACDHBCDHEABCDFIGJ $.
$}
${
syl3an2.1 $e |- ( ph -> ch ) $.
syl3an2.2 $e |- ( ( ps /\ ch /\ th ) -> ta ) $.
syl3an2 $p |- ( ( ps /\ ph /\ th ) -> ta ) $= ( w3a 3anim2i syl ) BADHBCDHEACBDFIGJ $.
$}
${
syl3an3.1 $e |- ( ph -> th ) $.
syl3an3.2 $e |- ( ( ps /\ ch /\ th ) -> ta ) $.
syl3an3 $p |- ( ( ps /\ ch /\ ph ) -> ta ) $= ( w3a 3anim3i syl ) BCAHBCDHEADBCFIGJ $.
$}
${
syl3an132.1 $e |- ( ph -> ps ) $.
syl3an132.2 $e |- ( ( ch /\ th ) -> ta ) $.
syl3an132.3 $e |- ( ( ps /\ ta ) -> et ) $.
syl3an132 $p |- ( ( ph /\ ch /\ th ) -> et ) $= ( wa syl2an 3impb ) ACDFABEFCDJGHIKL $.
$}
${
3adantl.1 $e |- ( ( ( ph /\ ps ) /\ ch ) -> th ) $.
3adantl1 $p |- ( ( ( ta /\ ph /\ ps ) /\ ch ) -> th ) $= ( w3a wa 3simpc sylan ) EABGABHCDEABIFJ $.
3adantl2 $p |- ( ( ( ph /\ ta /\ ps ) /\ ch ) -> th ) $= ( w3a wa 3simpb sylan ) AEBGABHCDAEBIFJ $.
3adantl3 $p |- ( ( ( ph /\ ps /\ ta ) /\ ch ) -> th ) $= ( w3a wa 3simpa sylan ) ABEGABHCDABEIFJ $.
$}
${
3adantr.1 $e |- ( ( ph /\ ( ps /\ ch ) ) -> th ) $.
3adantr1 $p |- ( ( ph /\ ( ta /\ ps /\ ch ) ) -> th ) $= ( w3a wa 3simpc sylan2 ) EBCGABCHDEBCIFJ $.
3adantr2 $p |- ( ( ph /\ ( ps /\ ta /\ ch ) ) -> th ) $= ( w3a wa 3simpb sylan2 ) BECGABCHDBECIFJ $.
3adantr3 $p |- ( ( ph /\ ( ps /\ ch /\ ta ) ) -> th ) $= ( w3a wa 3simpa sylan2 ) BCEGABCHDBCEIFJ $.
$}
${
ad4ant3.1 $e |- ( ( ph /\ ps /\ ch ) -> th ) $.
ad4ant123 $p |- ( ( ( ( ph /\ ps ) /\ ch ) /\ ta ) -> th ) $= ( wa 3expa adantr ) ABGCGDEABCDFHI $.
ad4ant124 $p |- ( ( ( ( ph /\ ps ) /\ ta ) /\ ch ) -> th ) $= ( wa 3expa adantlr ) ABGCDEABCDFHI $.
ad4ant134 $p |- ( ( ( ( ph /\ ta ) /\ ps ) /\ ch ) -> th ) $= ( 3expa adantllr ) ABCDEABCDFGH $.
ad4ant234 $p |- ( ( ( ( ta /\ ph ) /\ ps ) /\ ch ) -> th ) $= ( 3expa adantlll ) ABCDEABCDFGH $.
3adant1l $p |- ( ( ( ta /\ ph ) /\ ps /\ ch ) -> th ) $= ( wa simpr syl3an1 ) EAGABCDEAHFI $.
3adant1r $p |- ( ( ( ph /\ ta ) /\ ps /\ ch ) -> th ) $= ( wa simpl syl3an1 ) AEGABCDAEHFI $.
3adant2l $p |- ( ( ph /\ ( ta /\ ps ) /\ ch ) -> th ) $= ( wa simpr syl3an2 ) EBGABCDEBHFI $.
3adant2r $p |- ( ( ph /\ ( ps /\ ta ) /\ ch ) -> th ) $= ( wa simpl syl3an2 ) BEGABCDBEHFI $.
3adant3l $p |- ( ( ph /\ ps /\ ( ta /\ ch ) ) -> th ) $= ( wa simpr syl3an3 ) ECGABCDECHFI $.
3adant3r $p |- ( ( ph /\ ps /\ ( ch /\ ta ) ) -> th ) $= ( wa simpl syl3an3 ) CEGABCDCEHFI $.
3adant3r1 $p |- ( ( ph /\ ( ta /\ ps /\ ch ) ) -> th ) $= ( 3expb 3adantr1 ) ABCDEABCDFGH $.
3adant3r2 $p |- ( ( ph /\ ( ps /\ ta /\ ch ) ) -> th ) $= ( 3expb 3adantr2 ) ABCDEABCDFGH $.
3adant3r3 $p |- ( ( ph /\ ( ps /\ ch /\ ta ) ) -> th ) $= ( 3expb 3adantr3 ) ABCDEABCDFGH $.
$}
${
3ad2antl.1 $e |- ( ( ph /\ ch ) -> th ) $.
3ad2antl1 $p |- ( ( ( ph /\ ps /\ ta ) /\ ch ) -> th ) $= ( adantlr 3adantl2 ) AECDBACDEFGH $.
3ad2antl2 $p |- ( ( ( ps /\ ph /\ ta ) /\ ch ) -> th ) $= ( adantlr 3adantl1 ) AECDBACDEFGH $.
3ad2antl3 $p |- ( ( ( ps /\ ta /\ ph ) /\ ch ) -> th ) $= ( adantll 3adantl1 ) EACDBACDEFGH $.
3ad2antr1 $p |- ( ( ph /\ ( ch /\ ps /\ ta ) ) -> th ) $= ( adantrr 3adantr3 ) ACBDEACDBFGH $.
3ad2antr2 $p |- ( ( ph /\ ( ps /\ ch /\ ta ) ) -> th ) $= ( adantrl 3adantr3 ) ABCDEACDBFGH $.
3ad2antr3 $p |- ( ( ph /\ ( ps /\ ta /\ ch ) ) -> th ) $= ( adantrl 3adantr1 ) AECDBACDEFGH $.
$}
simpl1 $p |- ( ( ( ph /\ ps /\ ch ) /\ th ) -> ph ) $= ( simpl 3ad2antl1 ) ABDACADEF $.
simpl2 $p |- ( ( ( ph /\ ps /\ ch ) /\ th ) -> ps ) $= ( simpl 3ad2antl2 ) BADBCBDEF $.
simpl3 $p |- ( ( ( ph /\ ps /\ ch ) /\ th ) -> ch ) $= ( simpl 3ad2antl3 ) CADCBCDEF $.
simpr1 $p |- ( ( ph /\ ( ps /\ ch /\ th ) ) -> ps ) $= ( simpr 3ad2antr1 ) ACBBDABEF $.
simpr2 $p |- ( ( ph /\ ( ps /\ ch /\ th ) ) -> ch ) $= ( simpr 3ad2antr2 ) ABCCDACEF $.
simpr3 $p |- ( ( ph /\ ( ps /\ ch /\ th ) ) -> th ) $= ( simpr 3ad2antr3 ) ABDDCADEF $.
simp1l $p |- ( ( ( ph /\ ps ) /\ ch /\ th ) -> ph ) $= ( wa simpl 3ad2ant1 ) ABECADABFG $.
simp1r $p |- ( ( ( ph /\ ps ) /\ ch /\ th ) -> ps ) $= ( wa simpr 3ad2ant1 ) ABECBDABFG $.
simp2l $p |- ( ( ph /\ ( ps /\ ch ) /\ th ) -> ps ) $= ( wa simpl 3ad2ant2 ) BCEABDBCFG $.
simp2r $p |- ( ( ph /\ ( ps /\ ch ) /\ th ) -> ch ) $= ( wa simpr 3ad2ant2 ) BCEACDBCFG $.
simp3l $p |- ( ( ph /\ ps /\ ( ch /\ th ) ) -> ch ) $= ( wa simpl 3ad2ant3 ) CDEACBCDFG $.
simp3r $p |- ( ( ph /\ ps /\ ( ch /\ th ) ) -> th ) $= ( wa simpr 3ad2ant3 ) CDEADBCDFG $.
simp11 $p |- ( ( ( ph /\ ps /\ ch ) /\ th /\ ta ) -> ph ) $= ( w3a simp1 3ad2ant1 ) ABCFDAEABCGH $.
simp12 $p |- ( ( ( ph /\ ps /\ ch ) /\ th /\ ta ) -> ps ) $= ( w3a simp2 3ad2ant1 ) ABCFDBEABCGH $.
simp13 $p |- ( ( ( ph /\ ps /\ ch ) /\ th /\ ta ) -> ch ) $= ( w3a simp3 3ad2ant1 ) ABCFDCEABCGH $.
simp21 $p |- ( ( ph /\ ( ps /\ ch /\ th ) /\ ta ) -> ps ) $= ( w3a simp1 3ad2ant2 ) BCDFABEBCDGH $.
simp22 $p |- ( ( ph /\ ( ps /\ ch /\ th ) /\ ta ) -> ch ) $= ( w3a simp2 3ad2ant2 ) BCDFACEBCDGH $.
simp23 $p |- ( ( ph /\ ( ps /\ ch /\ th ) /\ ta ) -> th ) $= ( w3a simp3 3ad2ant2 ) BCDFADEBCDGH $.
simp31 $p |- ( ( ph /\ ps /\ ( ch /\ th /\ ta ) ) -> ch ) $= ( w3a simp1 3ad2ant3 ) CDEFACBCDEGH $.
simp32 $p |- ( ( ph /\ ps /\ ( ch /\ th /\ ta ) ) -> th ) $= ( w3a simp2 3ad2ant3 ) CDEFADBCDEGH $.
simp33 $p |- ( ( ph /\ ps /\ ( ch /\ th /\ ta ) ) -> ta ) $= ( w3a simp3 3ad2ant3 ) CDEFAEBCDEGH $.
simpll1 $p |- ( ( ( ( ph /\ ps /\ ch ) /\ th ) /\ ta ) -> ph ) $= ( w3a simp1 ad2antrr ) ABCFADEABCGH $.
simpll2 $p |- ( ( ( ( ph /\ ps /\ ch ) /\ th ) /\ ta ) -> ps ) $= ( w3a simp2 ad2antrr ) ABCFBDEABCGH $.
simpll3 $p |- ( ( ( ( ph /\ ps /\ ch ) /\ th ) /\ ta ) -> ch ) $= ( w3a simp3 ad2antrr ) ABCFCDEABCGH $.
simplr1 $p |- ( ( ( th /\ ( ph /\ ps /\ ch ) ) /\ ta ) -> ph ) $= ( w3a simp1 ad2antlr ) ABCFADEABCGH $.
simplr2 $p |- ( ( ( th /\ ( ph /\ ps /\ ch ) ) /\ ta ) -> ps ) $= ( w3a simp2 ad2antlr ) ABCFBDEABCGH $.
simplr3 $p |- ( ( ( th /\ ( ph /\ ps /\ ch ) ) /\ ta ) -> ch ) $= ( w3a simp3 ad2antlr ) ABCFCDEABCGH $.
simprl1 $p |- ( ( ta /\ ( ( ph /\ ps /\ ch ) /\ th ) ) -> ph ) $= ( w3a simp1 ad2antrl ) ABCFAEDABCGH $.
simprl2 $p |- ( ( ta /\ ( ( ph /\ ps /\ ch ) /\ th ) ) -> ps ) $= ( w3a simp2 ad2antrl ) ABCFBEDABCGH $.
simprl3 $p |- ( ( ta /\ ( ( ph /\ ps /\ ch ) /\ th ) ) -> ch ) $= ( w3a simp3 ad2antrl ) ABCFCEDABCGH $.
simprr1 $p |- ( ( ta /\ ( th /\ ( ph /\ ps /\ ch ) ) ) -> ph ) $= ( w3a simp1 ad2antll ) ABCFAEDABCGH $.
simprr2 $p |- ( ( ta /\ ( th /\ ( ph /\ ps /\ ch ) ) ) -> ps ) $= ( w3a simp2 ad2antll ) ABCFBEDABCGH $.
simprr3 $p |- ( ( ta /\ ( th /\ ( ph /\ ps /\ ch ) ) ) -> ch ) $= ( w3a simp3 ad2antll ) ABCFCEDABCGH $.
simpl1l $p |- ( ( ( ( ph /\ ps ) /\ ch /\ th ) /\ ta ) -> ph ) $= ( wa simpll 3ad2antl1 ) ABFCEADABEGH $.
simpl1r $p |- ( ( ( ( ph /\ ps ) /\ ch /\ th ) /\ ta ) -> ps ) $= ( wa simplr 3ad2antl1 ) ABFCEBDABEGH $.
simpl2l $p |- ( ( ( ch /\ ( ph /\ ps ) /\ th ) /\ ta ) -> ph ) $= ( wa simpll 3ad2antl2 ) ABFCEADABEGH $.
simpl2r $p |- ( ( ( ch /\ ( ph /\ ps ) /\ th ) /\ ta ) -> ps ) $= ( wa simplr 3ad2antl2 ) ABFCEBDABEGH $.
simpl3l $p |- ( ( ( ch /\ th /\ ( ph /\ ps ) ) /\ ta ) -> ph ) $= ( wa simpll 3ad2antl3 ) ABFCEADABEGH $.
simpl3r $p |- ( ( ( ch /\ th /\ ( ph /\ ps ) ) /\ ta ) -> ps ) $= ( wa simplr 3ad2antl3 ) ABFCEBDABEGH $.
simpr1l $p |- ( ( ta /\ ( ( ph /\ ps ) /\ ch /\ th ) ) -> ph ) $= ( wa simprl 3ad2antr1 ) ECABFADEABGH $.
simpr1r $p |- ( ( ta /\ ( ( ph /\ ps ) /\ ch /\ th ) ) -> ps ) $= ( wa simprr 3ad2antr1 ) ECABFBDEABGH $.
simpr2l $p |- ( ( ta /\ ( ch /\ ( ph /\ ps ) /\ th ) ) -> ph ) $= ( wa simprl 3ad2antr2 ) ECABFADEABGH $.
simpr2r $p |- ( ( ta /\ ( ch /\ ( ph /\ ps ) /\ th ) ) -> ps ) $= ( wa simprr 3ad2antr2 ) ECABFBDEABGH $.
simpr3l $p |- ( ( ta /\ ( ch /\ th /\ ( ph /\ ps ) ) ) -> ph ) $= ( wa simprl 3ad2antr3 ) ECABFADEABGH $.
simpr3r $p |- ( ( ta /\ ( ch /\ th /\ ( ph /\ ps ) ) ) -> ps ) $= ( wa simprr 3ad2antr3 ) ECABFBDEABGH $.
simp1ll $p |- ( ( ( ( ph /\ ps ) /\ ch ) /\ th /\ ta ) -> ph ) $= ( wa simpll 3ad2ant1 ) ABFCFDAEABCGH $.
simp1lr $p |- ( ( ( ( ph /\ ps ) /\ ch ) /\ th /\ ta ) -> ps ) $= ( wa simplr 3ad2ant1 ) ABFCFDBEABCGH $.
simp1rl $p |- ( ( ( ch /\ ( ph /\ ps ) ) /\ th /\ ta ) -> ph ) $= ( wa simprl 3ad2ant1 ) CABFFDAECABGH $.
simp1rr $p |- ( ( ( ch /\ ( ph /\ ps ) ) /\ th /\ ta ) -> ps ) $= ( wa simprr 3ad2ant1 ) CABFFDBECABGH $.
simp2ll $p |- ( ( th /\ ( ( ph /\ ps ) /\ ch ) /\ ta ) -> ph ) $= ( wa simpll 3ad2ant2 ) ABFCFDAEABCGH $.
simp2lr $p |- ( ( th /\ ( ( ph /\ ps ) /\ ch ) /\ ta ) -> ps ) $= ( wa simplr 3ad2ant2 ) ABFCFDBEABCGH $.
simp2rl $p |- ( ( th /\ ( ch /\ ( ph /\ ps ) ) /\ ta ) -> ph ) $= ( wa simprl 3ad2ant2 ) CABFFDAECABGH $.
simp2rr $p |- ( ( th /\ ( ch /\ ( ph /\ ps ) ) /\ ta ) -> ps ) $= ( wa simprr 3ad2ant2 ) CABFFDBECABGH $.
simp3ll $p |- ( ( th /\ ta /\ ( ( ph /\ ps ) /\ ch ) ) -> ph ) $= ( wa simpll 3ad2ant3 ) ABFCFDAEABCGH $.
simp3lr $p |- ( ( th /\ ta /\ ( ( ph /\ ps ) /\ ch ) ) -> ps ) $= ( wa simplr 3ad2ant3 ) ABFCFDBEABCGH $.
simp3rl $p |- ( ( th /\ ta /\ ( ch /\ ( ph /\ ps ) ) ) -> ph ) $= ( wa simprl 3ad2ant3 ) CABFFDAECABGH $.
simp3rr $p |- ( ( th /\ ta /\ ( ch /\ ( ph /\ ps ) ) ) -> ps ) $= ( wa simprr 3ad2ant3 ) CABFFDBECABGH $.
simpl11 $p |- ( ( ( ( ph /\ ps /\ ch ) /\ th /\ ta ) /\ et ) -> ph ) $= ( w3a simpl1 3ad2antl1 ) ABCGDFAEABCFHI $.
simpl12 $p |- ( ( ( ( ph /\ ps /\ ch ) /\ th /\ ta ) /\ et ) -> ps ) $= ( w3a simpl2 3ad2antl1 ) ABCGDFBEABCFHI $.
simpl13 $p |- ( ( ( ( ph /\ ps /\ ch ) /\ th /\ ta ) /\ et ) -> ch ) $= ( w3a simpl3 3ad2antl1 ) ABCGDFCEABCFHI $.
simpl21 $p |- ( ( ( th /\ ( ph /\ ps /\ ch ) /\ ta ) /\ et ) -> ph ) $= ( w3a simpl1 3ad2antl2 ) ABCGDFAEABCFHI $.
simpl22 $p |- ( ( ( th /\ ( ph /\ ps /\ ch ) /\ ta ) /\ et ) -> ps ) $= ( w3a simpl2 3ad2antl2 ) ABCGDFBEABCFHI $.
simpl23 $p |- ( ( ( th /\ ( ph /\ ps /\ ch ) /\ ta ) /\ et ) -> ch ) $= ( w3a simpl3 3ad2antl2 ) ABCGDFCEABCFHI $.
simpl31 $p |- ( ( ( th /\ ta /\ ( ph /\ ps /\ ch ) ) /\ et ) -> ph ) $= ( w3a simpl1 3ad2antl3 ) ABCGDFAEABCFHI $.
simpl32 $p |- ( ( ( th /\ ta /\ ( ph /\ ps /\ ch ) ) /\ et ) -> ps ) $= ( w3a simpl2 3ad2antl3 ) ABCGDFBEABCFHI $.
simpl33 $p |- ( ( ( th /\ ta /\ ( ph /\ ps /\ ch ) ) /\ et ) -> ch ) $= ( w3a simpl3 3ad2antl3 ) ABCGDFCEABCFHI $.
simpr11 $p |- ( ( et /\ ( ( ph /\ ps /\ ch ) /\ th /\ ta ) ) -> ph ) $= ( w3a simpr1 3ad2antr1 ) FDABCGAEFABCHI $.
simpr12 $p |- ( ( et /\ ( ( ph /\ ps /\ ch ) /\ th /\ ta ) ) -> ps ) $= ( w3a simpr2 3ad2antr1 ) FDABCGBEFABCHI $.
simpr13 $p |- ( ( et /\ ( ( ph /\ ps /\ ch ) /\ th /\ ta ) ) -> ch ) $= ( w3a simpr3 3ad2antr1 ) FDABCGCEFABCHI $.
simpr21 $p |- ( ( et /\ ( th /\ ( ph /\ ps /\ ch ) /\ ta ) ) -> ph ) $= ( w3a simpr1 3ad2antr2 ) FDABCGAEFABCHI $.
simpr22 $p |- ( ( et /\ ( th /\ ( ph /\ ps /\ ch ) /\ ta ) ) -> ps ) $= ( w3a simpr2 3ad2antr2 ) FDABCGBEFABCHI $.
simpr23 $p |- ( ( et /\ ( th /\ ( ph /\ ps /\ ch ) /\ ta ) ) -> ch ) $= ( w3a simpr3 3ad2antr2 ) FDABCGCEFABCHI $.
simpr31 $p |- ( ( et /\ ( th /\ ta /\ ( ph /\ ps /\ ch ) ) ) -> ph ) $= ( w3a simpr1 3ad2antr3 ) FDABCGAEFABCHI $.
simpr32 $p |- ( ( et /\ ( th /\ ta /\ ( ph /\ ps /\ ch ) ) ) -> ps ) $= ( w3a simpr2 3ad2antr3 ) FDABCGBEFABCHI $.
simpr33 $p |- ( ( et /\ ( th /\ ta /\ ( ph /\ ps /\ ch ) ) ) -> ch ) $= ( w3a simpr3 3ad2antr3 ) FDABCGCEFABCHI $.
simp1l1 $p |- ( ( ( ( ph /\ ps /\ ch ) /\ th ) /\ ta /\ et ) -> ph ) $= ( w3a wa simpl1 3ad2ant1 ) ABCGDHEAFABCDIJ $.
simp1l2 $p |- ( ( ( ( ph /\ ps /\ ch ) /\ th ) /\ ta /\ et ) -> ps ) $= ( w3a wa simpl2 3ad2ant1 ) ABCGDHEBFABCDIJ $.
simp1l3 $p |- ( ( ( ( ph /\ ps /\ ch ) /\ th ) /\ ta /\ et ) -> ch ) $= ( w3a wa simpl3 3ad2ant1 ) ABCGDHECFABCDIJ $.
simp1r1 $p |- ( ( ( th /\ ( ph /\ ps /\ ch ) ) /\ ta /\ et ) -> ph ) $= ( w3a wa simpr1 3ad2ant1 ) DABCGHEAFDABCIJ $.
simp1r2 $p |- ( ( ( th /\ ( ph /\ ps /\ ch ) ) /\ ta /\ et ) -> ps ) $= ( w3a wa simpr2 3ad2ant1 ) DABCGHEBFDABCIJ $.
simp1r3 $p |- ( ( ( th /\ ( ph /\ ps /\ ch ) ) /\ ta /\ et ) -> ch ) $= ( w3a wa simpr3 3ad2ant1 ) DABCGHECFDABCIJ $.
simp2l1 $p |- ( ( ta /\ ( ( ph /\ ps /\ ch ) /\ th ) /\ et ) -> ph ) $= ( w3a wa simpl1 3ad2ant2 ) ABCGDHEAFABCDIJ $.
simp2l2 $p |- ( ( ta /\ ( ( ph /\ ps /\ ch ) /\ th ) /\ et ) -> ps ) $= ( w3a wa simpl2 3ad2ant2 ) ABCGDHEBFABCDIJ $.
simp2l3 $p |- ( ( ta /\ ( ( ph /\ ps /\ ch ) /\ th ) /\ et ) -> ch ) $= ( w3a wa simpl3 3ad2ant2 ) ABCGDHECFABCDIJ $.
simp2r1 $p |- ( ( ta /\ ( th /\ ( ph /\ ps /\ ch ) ) /\ et ) -> ph ) $= ( w3a wa simpr1 3ad2ant2 ) DABCGHEAFDABCIJ $.
simp2r2 $p |- ( ( ta /\ ( th /\ ( ph /\ ps /\ ch ) ) /\ et ) -> ps ) $= ( w3a wa simpr2 3ad2ant2 ) DABCGHEBFDABCIJ $.
simp2r3 $p |- ( ( ta /\ ( th /\ ( ph /\ ps /\ ch ) ) /\ et ) -> ch ) $= ( w3a wa simpr3 3ad2ant2 ) DABCGHECFDABCIJ $.
simp3l1 $p |- ( ( ta /\ et /\ ( ( ph /\ ps /\ ch ) /\ th ) ) -> ph ) $= ( w3a wa simpl1 3ad2ant3 ) ABCGDHEAFABCDIJ $.
simp3l2 $p |- ( ( ta /\ et /\ ( ( ph /\ ps /\ ch ) /\ th ) ) -> ps ) $= ( w3a wa simpl2 3ad2ant3 ) ABCGDHEBFABCDIJ $.
simp3l3 $p |- ( ( ta /\ et /\ ( ( ph /\ ps /\ ch ) /\ th ) ) -> ch ) $= ( w3a wa simpl3 3ad2ant3 ) ABCGDHECFABCDIJ $.
simp3r1 $p |- ( ( ta /\ et /\ ( th /\ ( ph /\ ps /\ ch ) ) ) -> ph ) $= ( w3a wa simpr1 3ad2ant3 ) DABCGHEAFDABCIJ $.
simp3r2 $p |- ( ( ta /\ et /\ ( th /\ ( ph /\ ps /\ ch ) ) ) -> ps ) $= ( w3a wa simpr2 3ad2ant3 ) DABCGHEBFDABCIJ $.
simp3r3 $p |- ( ( ta /\ et /\ ( th /\ ( ph /\ ps /\ ch ) ) ) -> ch ) $= ( w3a wa simpr3 3ad2ant3 ) DABCGHECFDABCIJ $.
simp11l $p |- ( ( ( ( ph /\ ps ) /\ ch /\ th ) /\ ta /\ et ) -> ph ) $= ( wa w3a simp1l 3ad2ant1 ) ABGCDHEAFABCDIJ $.
simp11r $p |- ( ( ( ( ph /\ ps ) /\ ch /\ th ) /\ ta /\ et ) -> ps ) $= ( wa w3a simp1r 3ad2ant1 ) ABGCDHEBFABCDIJ $.
simp12l $p |- ( ( ( ch /\ ( ph /\ ps ) /\ th ) /\ ta /\ et ) -> ph ) $= ( wa w3a simp2l 3ad2ant1 ) CABGDHEAFCABDIJ $.
simp12r $p |- ( ( ( ch /\ ( ph /\ ps ) /\ th ) /\ ta /\ et ) -> ps ) $= ( wa w3a simp2r 3ad2ant1 ) CABGDHEBFCABDIJ $.
simp13l $p |- ( ( ( ch /\ th /\ ( ph /\ ps ) ) /\ ta /\ et ) -> ph ) $= ( wa w3a simp3l 3ad2ant1 ) CDABGHEAFCDABIJ $.
simp13r $p |- ( ( ( ch /\ th /\ ( ph /\ ps ) ) /\ ta /\ et ) -> ps ) $= ( wa w3a simp3r 3ad2ant1 ) CDABGHEBFCDABIJ $.
simp21l $p |- ( ( ta /\ ( ( ph /\ ps ) /\ ch /\ th ) /\ et ) -> ph ) $= ( wa w3a simp1l 3ad2ant2 ) ABGCDHEAFABCDIJ $.
simp21r $p |- ( ( ta /\ ( ( ph /\ ps ) /\ ch /\ th ) /\ et ) -> ps ) $= ( wa w3a simp1r 3ad2ant2 ) ABGCDHEBFABCDIJ $.
simp22l $p |- ( ( ta /\ ( ch /\ ( ph /\ ps ) /\ th ) /\ et ) -> ph ) $= ( wa w3a simp2l 3ad2ant2 ) CABGDHEAFCABDIJ $.
simp22r $p |- ( ( ta /\ ( ch /\ ( ph /\ ps ) /\ th ) /\ et ) -> ps ) $= ( wa w3a simp2r 3ad2ant2 ) CABGDHEBFCABDIJ $.
simp23l $p |- ( ( ta /\ ( ch /\ th /\ ( ph /\ ps ) ) /\ et ) -> ph ) $= ( wa w3a simp3l 3ad2ant2 ) CDABGHEAFCDABIJ $.
simp23r $p |- ( ( ta /\ ( ch /\ th /\ ( ph /\ ps ) ) /\ et ) -> ps ) $= ( wa w3a simp3r 3ad2ant2 ) CDABGHEBFCDABIJ $.
simp31l $p |- ( ( ta /\ et /\ ( ( ph /\ ps ) /\ ch /\ th ) ) -> ph ) $= ( wa w3a simp1l 3ad2ant3 ) ABGCDHEAFABCDIJ $.
simp31r $p |- ( ( ta /\ et /\ ( ( ph /\ ps ) /\ ch /\ th ) ) -> ps ) $= ( wa w3a simp1r 3ad2ant3 ) ABGCDHEBFABCDIJ $.
simp32l $p |- ( ( ta /\ et /\ ( ch /\ ( ph /\ ps ) /\ th ) ) -> ph ) $= ( wa w3a simp2l 3ad2ant3 ) CABGDHEAFCABDIJ $.
simp32r $p |- ( ( ta /\ et /\ ( ch /\ ( ph /\ ps ) /\ th ) ) -> ps ) $= ( wa w3a simp2r 3ad2ant3 ) CABGDHEBFCABDIJ $.
simp33l $p |- ( ( ta /\ et /\ ( ch /\ th /\ ( ph /\ ps ) ) ) -> ph ) $= ( wa w3a simp3l 3ad2ant3 ) CDABGHEAFCDABIJ $.
simp33r $p |- ( ( ta /\ et /\ ( ch /\ th /\ ( ph /\ ps ) ) ) -> ps ) $= ( wa w3a simp3r 3ad2ant3 ) CDABGHEBFCDABIJ $.
simp111 $p |- ( ( ( ( ph /\ ps /\ ch ) /\ th /\ ta ) /\ et /\ ze ) -> ph ) $= ( w3a simp11 3ad2ant1 ) ABCHDEHFAGABCDEIJ $.
simp112 $p |- ( ( ( ( ph /\ ps /\ ch ) /\ th /\ ta ) /\ et /\ ze ) -> ps ) $= ( w3a simp12 3ad2ant1 ) ABCHDEHFBGABCDEIJ $.
simp113 $p |- ( ( ( ( ph /\ ps /\ ch ) /\ th /\ ta ) /\ et /\ ze ) -> ch ) $= ( w3a simp13 3ad2ant1 ) ABCHDEHFCGABCDEIJ $.
simp121 $p |- ( ( ( th /\ ( ph /\ ps /\ ch ) /\ ta ) /\ et /\ ze ) -> ph ) $= ( w3a simp21 3ad2ant1 ) DABCHEHFAGDABCEIJ $.
simp122 $p |- ( ( ( th /\ ( ph /\ ps /\ ch ) /\ ta ) /\ et /\ ze ) -> ps ) $= ( w3a simp22 3ad2ant1 ) DABCHEHFBGDABCEIJ $.
simp123 $p |- ( ( ( th /\ ( ph /\ ps /\ ch ) /\ ta ) /\ et /\ ze ) -> ch ) $= ( w3a simp23 3ad2ant1 ) DABCHEHFCGDABCEIJ $.
simp131 $p |- ( ( ( th /\ ta /\ ( ph /\ ps /\ ch ) ) /\ et /\ ze ) -> ph ) $= ( w3a simp31 3ad2ant1 ) DEABCHHFAGDEABCIJ $.
simp132 $p |- ( ( ( th /\ ta /\ ( ph /\ ps /\ ch ) ) /\ et /\ ze ) -> ps ) $= ( w3a simp32 3ad2ant1 ) DEABCHHFBGDEABCIJ $.
simp133 $p |- ( ( ( th /\ ta /\ ( ph /\ ps /\ ch ) ) /\ et /\ ze ) -> ch ) $= ( w3a simp33 3ad2ant1 ) DEABCHHFCGDEABCIJ $.
simp211 $p |- ( ( et /\ ( ( ph /\ ps /\ ch ) /\ th /\ ta ) /\ ze ) -> ph ) $= ( w3a simp11 3ad2ant2 ) ABCHDEHFAGABCDEIJ $.
simp212 $p |- ( ( et /\ ( ( ph /\ ps /\ ch ) /\ th /\ ta ) /\ ze ) -> ps ) $= ( w3a simp12 3ad2ant2 ) ABCHDEHFBGABCDEIJ $.
simp213 $p |- ( ( et /\ ( ( ph /\ ps /\ ch ) /\ th /\ ta ) /\ ze ) -> ch ) $= ( w3a simp13 3ad2ant2 ) ABCHDEHFCGABCDEIJ $.
simp221 $p |- ( ( et /\ ( th /\ ( ph /\ ps /\ ch ) /\ ta ) /\ ze ) -> ph ) $= ( w3a simp21 3ad2ant2 ) DABCHEHFAGDABCEIJ $.
simp222 $p |- ( ( et /\ ( th /\ ( ph /\ ps /\ ch ) /\ ta ) /\ ze ) -> ps ) $= ( w3a simp22 3ad2ant2 ) DABCHEHFBGDABCEIJ $.
simp223 $p |- ( ( et /\ ( th /\ ( ph /\ ps /\ ch ) /\ ta ) /\ ze ) -> ch ) $= ( w3a simp23 3ad2ant2 ) DABCHEHFCGDABCEIJ $.
simp231 $p |- ( ( et /\ ( th /\ ta /\ ( ph /\ ps /\ ch ) ) /\ ze ) -> ph ) $= ( w3a simp31 3ad2ant2 ) DEABCHHFAGDEABCIJ $.
simp232 $p |- ( ( et /\ ( th /\ ta /\ ( ph /\ ps /\ ch ) ) /\ ze ) -> ps ) $= ( w3a simp32 3ad2ant2 ) DEABCHHFBGDEABCIJ $.
simp233 $p |- ( ( et /\ ( th /\ ta /\ ( ph /\ ps /\ ch ) ) /\ ze ) -> ch ) $= ( w3a simp33 3ad2ant2 ) DEABCHHFCGDEABCIJ $.
simp311 $p |- ( ( et /\ ze /\ ( ( ph /\ ps /\ ch ) /\ th /\ ta ) ) -> ph ) $= ( w3a simp11 3ad2ant3 ) ABCHDEHFAGABCDEIJ $.
simp312 $p |- ( ( et /\ ze /\ ( ( ph /\ ps /\ ch ) /\ th /\ ta ) ) -> ps ) $= ( w3a simp12 3ad2ant3 ) ABCHDEHFBGABCDEIJ $.
simp313 $p |- ( ( et /\ ze /\ ( ( ph /\ ps /\ ch ) /\ th /\ ta ) ) -> ch ) $= ( w3a simp13 3ad2ant3 ) ABCHDEHFCGABCDEIJ $.
simp321 $p |- ( ( et /\ ze /\ ( th /\ ( ph /\ ps /\ ch ) /\ ta ) ) -> ph ) $= ( w3a simp21 3ad2ant3 ) DABCHEHFAGDABCEIJ $.
simp322 $p |- ( ( et /\ ze /\ ( th /\ ( ph /\ ps /\ ch ) /\ ta ) ) -> ps ) $= ( w3a simp22 3ad2ant3 ) DABCHEHFBGDABCEIJ $.
simp323 $p |- ( ( et /\ ze /\ ( th /\ ( ph /\ ps /\ ch ) /\ ta ) ) -> ch ) $= ( w3a simp23 3ad2ant3 ) DABCHEHFCGDABCEIJ $.
simp331 $p |- ( ( et /\ ze /\ ( th /\ ta /\ ( ph /\ ps /\ ch ) ) ) -> ph ) $= ( w3a simp31 3ad2ant3 ) DEABCHHFAGDEABCIJ $.
simp332 $p |- ( ( et /\ ze /\ ( th /\ ta /\ ( ph /\ ps /\ ch ) ) ) -> ps ) $= ( w3a simp32 3ad2ant3 ) DEABCHHFBGDEABCIJ $.
simp333 $p |- ( ( et /\ ze /\ ( th /\ ta /\ ( ph /\ ps /\ ch ) ) ) -> ch ) $= ( w3a simp33 3ad2ant3 ) DEABCHHFCGDEABCIJ $.
${
3anibar.1 $e |- ( ( ph /\ ps /\ ch ) -> ( th <-> ( ch /\ ta ) ) ) $.
3anibar $p |- ( ( ph /\ ps /\ ch ) -> ( th <-> ta ) ) $= ( w3a simp3 mpbirand ) ABCGDCEABCHFI $.
$}
3mix1 $p |- ( ph -> ( ph \/ ps \/ ch ) ) $= ( wo w3o orc 3orass sylibr ) AABCDZDABCEAIFABCGH $.
3mix2 $p |- ( ph -> ( ps \/ ph \/ ch ) ) $= ( w3o 3mix1 3orrot sylibr ) AACBDBACDACBEBACFG $.
3mix3 $p |- ( ph -> ( ps \/ ch \/ ph ) ) $= ( w3o 3mix1 3orrot sylib ) AABCDBCADABCEABCFG $.
${
3mixi.1 $e |- ph $.
3mix1i $p |- ( ph \/ ps \/ ch ) $= ( w3o 3mix1 ax-mp ) AABCEDABCFG $.
3mix2i $p |- ( ps \/ ph \/ ch ) $= ( w3o 3mix2 ax-mp ) ABACEDABCFG $.
3mix3i $p |- ( ps \/ ch \/ ph ) $= ( w3o 3mix3 ax-mp ) ABCAEDABCFG $.
$}
${
3mixd.1 $e |- ( ph -> ps ) $.
3mix1d $p |- ( ph -> ( ps \/ ch \/ th ) ) $= ( w3o 3mix1 syl ) ABBCDFEBCDGH $.
3mix2d $p |- ( ph -> ( ch \/ ps \/ th ) ) $= ( w3o 3mix2 syl ) ABCBDFEBCDGH $.
3mix3d $p |- ( ph -> ( ch \/ th \/ ps ) ) $= ( w3o 3mix3 syl ) ABCDBFEBCDGH $.
$}
${
3pm3.2i.1 $e |- ph $.
3pm3.2i.2 $e |- ps $.
3pm3.2i.3 $e |- ch $.
3pm3.2i $p |- ( ph /\ ps /\ ch ) $= ( w3a wa pm3.2i df-3an mpbir2an ) ABCGABHCABDEIFABCJK $.
$}
pm3.2an3 $p |- ( ph -> ( ps -> ( ch -> ( ph /\ ps /\ ch ) ) ) ) $= ( w3a id 3exp ) ABCABCDZGEF $.
${
mpbir3an.1 $e |- ps $.
mpbir3an.2 $e |- ch $.
mpbir3an.3 $e |- th $.
mpbir3an.4 $e |- ( ph <-> ( ps /\ ch /\ th ) ) $.
mpbir3an $p |- ph $= ( w3a 3pm3.2i mpbir ) ABCDIBCDEFGJHK $.
$}
${
mpbir3and.1 $e |- ( ph -> ch ) $.
mpbir3and.2 $e |- ( ph -> th ) $.
mpbir3and.3 $e |- ( ph -> ta ) $.
mpbir3and.4 $e |- ( ph -> ( ps <-> ( ch /\ th /\ ta ) ) ) $.
mpbir3and $p |- ( ph -> ps ) $= ( w3a 3jca mpbird ) ABCDEJACDEFGHKIL $.
$}
${
syl3anbrc.1 $e |- ( ph -> ps ) $.
syl3anbrc.2 $e |- ( ph -> ch ) $.
syl3anbrc.3 $e |- ( ph -> th ) $.
syl3anbrc.4 $e |- ( ta <-> ( ps /\ ch /\ th ) ) $.
syl3anbrc $p |- ( ph -> ta ) $= ( w3a 3jca sylibr ) ABCDJEABCDFGHKIL $.
$}
${
syl21anbrc.1 $e |- ( ph -> ps ) $.
syl21anbrc.2 $e |- ( ph -> ch ) $.
syl21anbrc.3 $e |- ( ph -> th ) $.
syl21anbrc.4 $e |- ( ta <-> ( ( ps /\ ch ) /\ th ) ) $.
syl21anbrc $p |- ( ph -> ta ) $= ( wa jca31 sylibr ) ABCJDJEABCDFGHKIL $.
$}
${
3imp3i2an.1 $e |- ( ( ph /\ ps /\ ch ) -> th ) $.
3imp3i2an.2 $e |- ( ( ph /\ ch ) -> ta ) $.
3imp3i2an.3 $e |- ( ( th /\ ta ) -> et ) $.
3imp3i2an $p |- ( ( ph /\ ps /\ ch ) -> et ) $= ( w3a 3adant2 syl2anc ) ABCJDEFGACEBHKIL $.
$}
${
ex3.1 $e |- ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) -> ta ) $.
ex3 $p |- ( ( ph /\ ps /\ ch ) -> ( th -> ta ) ) $= ( wi wa ex 3impa ) ABCDEGABHCHDEFIJ $.
$}
${
3imp1.1 $e |- ( ph -> ( ps -> ( ch -> ( th -> ta ) ) ) ) $.
3imp1 $p |- ( ( ( ph /\ ps /\ ch ) /\ th ) -> ta ) $= ( w3a wi 3imp imp ) ABCGDEABCDEHFIJ $.
3impd $p |- ( ph -> ( ( ps /\ ch /\ th ) -> ta ) ) $= ( w3a wi com4l 3imp com12 ) BCDGAEBCDAEHABCDEFIJK $.
3imp2 $p |- ( ( ph /\ ( ps /\ ch /\ th ) ) -> ta ) $= ( w3a 3impd imp ) ABCDGEABCDEFHI $.
$}
${
3impdi.1 $e |- ( ( ( ph /\ ps ) /\ ( ph /\ ch ) ) -> th ) $.
3impdi $p |- ( ( ph /\ ps /\ ch ) -> th ) $= ( anandis 3impb ) ABCDABCDEFG $.
$}
${
3impdir.1 $e |- ( ( ( ph /\ ps ) /\ ( ch /\ ps ) ) -> th ) $.
3impdir $p |- ( ( ph /\ ch /\ ps ) -> th ) $= ( anandirs 3impa ) ACBDACBDEFG $.
$}
${
3exp1.1 $e |- ( ( ( ph /\ ps /\ ch ) /\ th ) -> ta ) $.
3exp1 $p |- ( ph -> ( ps -> ( ch -> ( th -> ta ) ) ) ) $= ( wi w3a ex 3exp ) ABCDEGABCHDEFIJ $.
$}
${
3expd.1 $e |- ( ph -> ( ( ps /\ ch /\ th ) -> ta ) ) $.
3expd $p |- ( ph -> ( ps -> ( ch -> ( th -> ta ) ) ) ) $= ( wi w3a com12 3exp com4r ) BCDAEBCDAEGABCDHEFIJK $.
$}
${
3exp2.1 $e |- ( ( ph /\ ( ps /\ ch /\ th ) ) -> ta ) $.
3exp2 $p |- ( ph -> ( ps -> ( ch -> ( th -> ta ) ) ) ) $= ( w3a ex 3expd ) ABCDEABCDGEFHI $.
$}
${
exp5o.1 $e |- ( ( ph /\ ps /\ ch ) -> ( ( th /\ ta ) -> et ) ) $.
exp5o $p |- ( ph -> ( ps -> ( ch -> ( th -> ( ta -> et ) ) ) ) ) $= ( wi w3a expd 3exp ) ABCDEFHHABCIDEFGJK $.
$}
${
exp516.1 $e |- ( ( ( ph /\ ( ps /\ ch /\ th ) ) /\ ta ) -> et ) $.
exp516 $p |- ( ph -> ( ps -> ( ch -> ( th -> ( ta -> et ) ) ) ) ) $= ( wi w3a exp31 3expd ) ABCDEFHABCDIEFGJK $.
$}
${
exp520.1 $e |- ( ( ( ph /\ ps /\ ch ) /\ ( th /\ ta ) ) -> et ) $.
exp520 $p |- ( ph -> ( ps -> ( ch -> ( th -> ( ta -> et ) ) ) ) ) $= ( w3a wa ex exp5o ) ABCDEFABCHDEIFGJK $.
$}
3impexp $p |- ( ( ( ph /\ ps /\ ch ) -> th ) <-> ( ph -> ( ps -> ( ch -> th ) ) ) ) $= ( w3a wi id 3expd 3impd impbii ) ABCEDFZABCDFFFZKABCDKGHLABCDLGIJ $.
${
3an1rs.1 $e |- ( ( ( ph /\ ps /\ ch ) /\ th ) -> ta ) $.
3an1rs $p |- ( ( ( ph /\ ps /\ th ) /\ ch ) -> ta ) $= ( 3exp1 com34 3imp1 ) ABDCEABCDEABCDEFGHI $.
$}
13an22anass $p |- ( ( ph /\ ( ps /\ ch /\ th ) ) <-> ( ( ph /\ ps ) /\ ( ch /\ th ) ) ) $= ( w3a wa 3anass bianass ) BCDEBCDFABCDGH $.
13an22anassOLD $p |- ( ( ph /\ ( ps /\ ch /\ th ) ) <-> ( ( ph /\ ps ) /\ ( ch /\ th ) ) ) $= ( wa w3a an2anr an4 bitri an43 3bitr2ri 3an4anass ancom ) ABECDEEZBCEDAEEZB CDFZAEAPEOCBEADEEZACEDBEEZNBCDAGRCAEBDEEQACDBGCABDHIACDBJKBCDALPAMK $.
${
3anasss.1 $e |- ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) -> ta ) $.
3anasss $p |- ( ( ph /\ ( ps /\ ch /\ th ) ) -> ta ) $= ( w3a wa 13an22anass anasss sylbi ) ABCDGHABHZCDHHEABCDILCDEFJK $.
$}
${
3anassrs.1 $e |- ( ( ph /\ ( ps /\ ch /\ th ) ) -> ta ) $.
3anassrs $p |- ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) -> ta ) $= ( 3exp2 imp41 ) ABCDEABCDEFGH $.
$}
4anpull2 $p |- ( ( ( ph /\ ps ) /\ ( ch /\ th ) ) <-> ( ( ph /\ ch /\ th ) /\ ps ) ) $= ( wa w3a an42 3an4anass bitr4i ) ABECDEEACEDBEEACDFBEABCDGACDBHI $.
4anpull2OLD $p |- ( ( ( ph /\ ps ) /\ ( ch /\ th ) ) <-> ( ( ph /\ ch /\ th ) /\ ps ) ) $= ( wa w3a anass 3anass anbi1i ancom anbi2i 3bitr4ri bitri ) ABECDEZEABNEZEZA CDFZBEZABNGANEZBEANBEZERPANBGQSBACDHIOTABNJKLM $.
${
ad5ant.1 $e |- ( ( ph /\ ps /\ ch ) -> th ) $.
ad5ant245 $p |- ( ( ( ( ( ta /\ ph ) /\ et ) /\ ps ) /\ ch ) -> th ) $= ( wa 3adant1l ad4ant134 ) EAHBCDFABCDEGIJ $.
ad5ant234 $p |- ( ( ( ( ( ta /\ ph ) /\ ps ) /\ ch ) /\ et ) -> th ) $= ( wa ad4ant234 adantr ) EAHBHCHDFABCDEGIJ $.
ad5ant235 $p |- ( ( ( ( ( ta /\ ph ) /\ ps ) /\ et ) /\ ch ) -> th ) $= ( wa ad4ant234 adantlr ) EAHBHCDFABCDEGIJ $.
ad5ant123 $p |- ( ( ( ( ( ph /\ ps ) /\ ch ) /\ ta ) /\ et ) -> th ) $= ( wa 3expa ad2antrr ) ABHCHDEFABCDGIJ $.
ad5ant124 $p |- ( ( ( ( ( ph /\ ps ) /\ ta ) /\ ch ) /\ et ) -> th ) $= ( wa 3expa ad4ant13 ) ABHCDEFABCDGIJ $.
ad5ant124OLD $p |- ( ( ( ( ( ph /\ ps ) /\ ta ) /\ ch ) /\ et ) -> th ) $= ( wa ad4ant124 adantr ) ABHEHCHDFABCDEGIJ $.
ad5ant125 $p |- ( ( ( ( ( ph /\ ps ) /\ ta ) /\ et ) /\ ch ) -> th ) $= ( wa 3expa ad4ant14 ) ABHCDEFABCDGIJ $.
ad5ant125OLD $p |- ( ( ( ( ( ph /\ ps ) /\ ta ) /\ et ) /\ ch ) -> th ) $= ( wa wi 3expia 2a1d imp41 ) ABHZEFCDMCDIEFABCDGJKL $.
ad5ant134 $p |- ( ( ( ( ( ph /\ ta ) /\ ps ) /\ ch ) /\ et ) -> th ) $= ( ad4ant123 adantl3r ) ABCFDEABCDFGHI $.
ad5ant134OLD $p |- ( ( ( ( ( ph /\ ta ) /\ ps ) /\ ch ) /\ et ) -> th ) $= ( wa ad4ant134 adantr ) AEHBHCHDFABCDEGIJ $.
ad5ant135 $p |- ( ( ( ( ( ph /\ ta ) /\ ps ) /\ et ) /\ ch ) -> th ) $= ( ad4ant124 adantl3r ) ABFCDEABCDFGHI $.
ad5ant135OLD $p |- ( ( ( ( ( ph /\ ta ) /\ ps ) /\ et ) /\ ch ) -> th ) $= ( wa ad4ant134 adantlr ) AEHBHCDFABCDEGIJ $.
ad5ant145 $p |- ( ( ( ( ( ph /\ ta ) /\ et ) /\ ps ) /\ ch ) -> th ) $= ( wa ad4ant134 adantllr ) AEHBCDFABCDEGIJ $.
$}
${
ad5ant2345.1 $e |- ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) -> ta ) $.
ad5ant2345 $p |- ( ( ( ( ( et /\ ph ) /\ ps ) /\ ch ) /\ th ) -> ta ) $= ( wa wi exp41 adantl imp41 ) FAHBCDEABCDEIIIFABCDEGJKL $.
$}
${
syl3anc.1 $e |- ( ph -> ps ) $.
syl3anc.2 $e |- ( ph -> ch ) $.
syl3anc.3 $e |- ( ph -> th ) $.
${
syl3anc.4 $e |- ( ( ps /\ ch /\ th ) -> ta ) $.
syl3anc $p |- ( ph -> ta ) $= ( w3a 3jca syl ) ABCDJEABCDFGHKIL $.
$}
syl3Xanc.4 $e |- ( ph -> ta ) $.
${
syl13anc.5 $e |- ( ( ps /\ ( ch /\ th /\ ta ) ) -> et ) $.
syl13anc $p |- ( ph -> et ) $= ( w3a 3jca syl2anc ) ABCDELFGACDEHIJMKN $.
$}
${
syl31anc.5 $e |- ( ( ( ps /\ ch /\ th ) /\ ta ) -> et ) $.
syl31anc $p |- ( ph -> et ) $= ( w3a 3jca syl2anc ) ABCDLEFABCDGHIMJKN $.
$}
${
syl112anc.5 $e |- ( ( ps /\ ch /\ ( th /\ ta ) ) -> et ) $.
syl112anc $p |- ( ph -> et ) $= ( wa jca syl3anc ) ABCDELFGHADEIJMKN $.
$}
${
syl121anc.5 $e |- ( ( ps /\ ( ch /\ th ) /\ ta ) -> et ) $.
syl121anc $p |- ( ph -> et ) $= ( wa jca syl3anc ) ABCDLEFGACDHIMJKN $.
$}
${
syl211anc.5 $e |- ( ( ( ps /\ ch ) /\ th /\ ta ) -> et ) $.
syl211anc $p |- ( ph -> et ) $= ( wa jca syl3anc ) ABCLDEFABCGHMIJKN $.
$}
syl23anc.5 $e |- ( ph -> et ) $.
${
syl23anc.6 $e |- ( ( ( ps /\ ch ) /\ ( th /\ ta /\ et ) ) -> ze ) $.
syl23anc $p |- ( ph -> ze ) $= ( wa jca syl13anc ) ABCNDEFGABCHIOJKLMP $.
$}
${
syl32anc.6 $e |- ( ( ( ps /\ ch /\ th ) /\ ( ta /\ et ) ) -> ze ) $.
syl32anc $p |- ( ph -> ze ) $= ( wa jca syl31anc ) ABCDEFNGHIJAEFKLOMP $.
$}
${
syl122anc.6 $e |- ( ( ps /\ ( ch /\ th ) /\ ( ta /\ et ) ) -> ze ) $.
syl122anc $p |- ( ph -> ze ) $= ( wa jca syl121anc ) ABCDEFNGHIJAEFKLOMP $.
$}
${
syl212anc.6 $e |- ( ( ( ps /\ ch ) /\ th /\ ( ta /\ et ) ) -> ze ) $.
syl212anc $p |- ( ph -> ze ) $= ( wa jca syl211anc ) ABCDEFNGHIJAEFKLOMP $.
$}
${
syl221anc.6 $e |- ( ( ( ps /\ ch ) /\ ( th /\ ta ) /\ et ) -> ze ) $.
syl221anc $p |- ( ph -> ze ) $= ( wa jca syl211anc ) ABCDENFGHIADEJKOLMP $.
$}
${
syl113anc.6 $e |- ( ( ps /\ ch /\ ( th /\ ta /\ et ) ) -> ze ) $.
syl113anc $p |- ( ph -> ze ) $= ( w3a 3jca syl3anc ) ABCDEFNGHIADEFJKLOMP $.
$}
${
syl131anc.6 $e |- ( ( ps /\ ( ch /\ th /\ ta ) /\ et ) -> ze ) $.
syl131anc $p |- ( ph -> ze ) $= ( w3a 3jca syl3anc ) ABCDENFGHACDEIJKOLMP $.
$}
${
syl311anc.6 $e |- ( ( ( ps /\ ch /\ th ) /\ ta /\ et ) -> ze ) $.
syl311anc $p |- ( ph -> ze ) $= ( w3a 3jca syl3anc ) ABCDNEFGABCDHIJOKLMP $.
$}
syl33anc.6 $e |- ( ph -> ze ) $.
${
syl33anc.7 $e |- ( ( ( ps /\ ch /\ th ) /\ ( ta /\ et /\ ze ) ) -> si ) $.
syl33anc $p |- ( ph -> si ) $= ( w3a 3jca syl13anc ) ABCDPEFGHABCDIJKQLMNOR $.
$}
${
syl222anc.7 $e |- ( ( ( ps /\ ch ) /\ ( th /\ ta ) /\ ( et /\ ze ) ) -> si ) $.
syl222anc $p |- ( ph -> si ) $= ( wa jca syl221anc ) ABCDEFGPHIJKLAFGMNQOR $.
$}
${
syl123anc.7 $e |- ( ( ps /\ ( ch /\ th ) /\ ( ta /\ et /\ ze ) ) -> si ) $.
syl123anc $p |- ( ph -> si ) $= ( wa jca syl113anc ) ABCDPEFGHIACDJKQLMNOR $.
$}
${
syl132anc.7 $e |- ( ( ps /\ ( ch /\ th /\ ta ) /\ ( et /\ ze ) ) -> si ) $.
syl132anc $p |- ( ph -> si ) $= ( wa jca syl131anc ) ABCDEFGPHIJKLAFGMNQOR $.
$}
${
syl213anc.7 $e |- ( ( ( ps /\ ch ) /\ th /\ ( ta /\ et /\ ze ) ) -> si ) $.
syl213anc $p |- ( ph -> si ) $= ( wa jca syl113anc ) ABCPDEFGHABCIJQKLMNOR $.
$}
${
syl231anc.7 $e |- ( ( ( ps /\ ch ) /\ ( th /\ ta /\ et ) /\ ze ) -> si ) $.
syl231anc $p |- ( ph -> si ) $= ( wa jca syl131anc ) ABCPDEFGHABCIJQKLMNOR $.
$}
${
syl312anc.7 $e |- ( ( ( ps /\ ch /\ th ) /\ ta /\ ( et /\ ze ) ) -> si ) $.
syl312anc $p |- ( ph -> si ) $= ( wa jca syl311anc ) ABCDEFGPHIJKLAFGMNQOR $.
$}
${
syl321anc.7 $e |- ( ( ( ps /\ ch /\ th ) /\ ( ta /\ et ) /\ ze ) -> si ) $.
syl321anc $p |- ( ph -> si ) $= ( wa jca syl311anc ) ABCDEFPGHIJKAEFLMQNOR $.
$}
syl133anc.7 $e |- ( ph -> si ) $.
${
syl133anc.8 $e |- ( ( ps /\ ( ch /\ th /\ ta ) /\ ( et /\ ze /\ si ) ) -> rh ) $.
syl133anc $p |- ( ph -> rh ) $= ( w3a 3jca syl131anc ) ABCDEFGHRIJKLMAFGHNOPSQT $.
$}
${
syl313anc.8 $e |- ( ( ( ps /\ ch /\ th ) /\ ta /\ ( et /\ ze /\ si ) ) -> rh ) $.
syl313anc $p |- ( ph -> rh ) $= ( w3a 3jca syl311anc ) ABCDEFGHRIJKLMAFGHNOPSQT $.
$}
${
syl331anc.8 $e |- ( ( ( ps /\ ch /\ th ) /\ ( ta /\ et /\ ze ) /\ si ) -> rh ) $.
syl331anc $p |- ( ph -> rh ) $= ( w3a 3jca syl311anc ) ABCDEFGRHIJKLAEFGMNOSPQT $.
$}
${
syl223anc.8 $e |- ( ( ( ps /\ ch ) /\ ( th /\ ta ) /\ ( et /\ ze /\ si ) ) -> rh ) $.
syl223anc $p |- ( ph -> rh ) $= ( wa jca syl213anc ) ABCDERFGHIJKADELMSNOPQT $.
$}
${
syl232anc.8 $e |- ( ( ( ps /\ ch ) /\ ( th /\ ta /\ et ) /\ ( ze /\ si ) ) -> rh ) $.
syl232anc $p |- ( ph -> rh ) $= ( wa jca syl231anc ) ABCDEFGHRIJKLMNAGHOPSQT $.
$}
${
syl322anc.8 $e |- ( ( ( ps /\ ch /\ th ) /\ ( ta /\ et ) /\ ( ze /\ si ) ) -> rh ) $.
syl322anc $p |- ( ph -> rh ) $= ( wa jca syl321anc ) ABCDEFGHRIJKLMNAGHOPSQT $.
$}
syl233anc.8 $e |- ( ph -> rh ) $.
${
syl233anc.9 $e |- ( ( ( ps /\ ch ) /\ ( th /\ ta /\ et ) /\ ( ze /\ si /\ rh ) ) -> mu ) $.
syl233anc $p |- ( ph -> mu ) $= ( wa jca syl133anc ) ABCTDEFGHIJABCKLUAMNOPQRSUB $.
$}
${
syl323anc.9 $e |- ( ( ( ps /\ ch /\ th ) /\ ( ta /\ et ) /\ ( ze /\ si /\ rh ) ) -> mu ) $.
syl323anc $p |- ( ph -> mu ) $= ( wa jca syl313anc ) ABCDEFTGHIJKLMAEFNOUAPQRSUB $.
$}
${
syl332anc.9 $e |- ( ( ( ps /\ ch /\ th ) /\ ( ta /\ et /\ ze ) /\ ( si /\ rh ) ) -> mu ) $.
syl332anc $p |- ( ph -> mu ) $= ( wa jca syl331anc ) ABCDEFGHITJKLMNOPAHIQRUASUB $.
$}
syl333anc.9 $e |- ( ph -> mu ) $.
${
syl333anc.10 $e |- ( ( ( ps /\ ch /\ th ) /\ ( ta /\ et /\ ze ) /\ ( si /\ rh /\ mu ) ) -> la ) $.
syl333anc $p |- ( ph -> la ) $= ( w3a 3jca syl331anc ) ABCDEFGHIJUBKLMNOPQAHIJRSTUCUAUD $.
$}
$}
${
syl3an1b.1 $e |- ( ph <-> ps ) $.
syl3an1b.2 $e |- ( ( ps /\ ch /\ th ) -> ta ) $.
syl3an1b $p |- ( ( ph /\ ch /\ th ) -> ta ) $= ( biimpi syl3an1 ) ABCDEABFHGI $.
$}
${
syl3an2b.1 $e |- ( ph <-> ch ) $.
syl3an2b.2 $e |- ( ( ps /\ ch /\ th ) -> ta ) $.
syl3an2b $p |- ( ( ps /\ ph /\ th ) -> ta ) $= ( biimpi syl3an2 ) ABCDEACFHGI $.
$}
${
syl3an3b.1 $e |- ( ph <-> th ) $.
syl3an3b.2 $e |- ( ( ps /\ ch /\ th ) -> ta ) $.
syl3an3b $p |- ( ( ps /\ ch /\ ph ) -> ta ) $= ( biimpi syl3an3 ) ABCDEADFHGI $.
$}
${
syl3an1br.1 $e |- ( ps <-> ph ) $.
syl3an1br.2 $e |- ( ( ps /\ ch /\ th ) -> ta ) $.
syl3an1br $p |- ( ( ph /\ ch /\ th ) -> ta ) $= ( biimpri syl3an1 ) ABCDEBAFHGI $.
$}
${
syl3an2br.1 $e |- ( ch <-> ph ) $.
syl3an2br.2 $e |- ( ( ps /\ ch /\ th ) -> ta ) $.
syl3an2br $p |- ( ( ps /\ ph /\ th ) -> ta ) $= ( biimpri syl3an2 ) ABCDECAFHGI $.
$}
${
syl3an3br.1 $e |- ( th <-> ph ) $.
syl3an3br.2 $e |- ( ( ps /\ ch /\ th ) -> ta ) $.
syl3an3br $p |- ( ( ps /\ ch /\ ph ) -> ta ) $= ( biimpri syl3an3 ) ABCDEDAFHGI $.
$}
${
syld3an3.1 $e |- ( ( ph /\ ps /\ ch ) -> th ) $.
syld3an3.2 $e |- ( ( ph /\ ps /\ th ) -> ta ) $.
syld3an3 $p |- ( ( ph /\ ps /\ ch ) -> ta ) $= ( w3a simp1 simp2 syl3anc ) ABCHABDEABCIABCJFGK $.
$}
${
syld3an1.1 $e |- ( ( ch /\ ps /\ th ) -> ph ) $.
syld3an1.2 $e |- ( ( ph /\ ps /\ th ) -> ta ) $.
syld3an1 $p |- ( ( ch /\ ps /\ th ) -> ta ) $= ( w3a simp2 simp3 syl3anc ) CBDHABDEFCBDICBDJGK $.
$}
${
syld3an2.1 $e |- ( ( ph /\ ch /\ th ) -> ps ) $.
syld3an2.2 $e |- ( ( ph /\ ps /\ th ) -> ta ) $.
syld3an2 $p |- ( ( ph /\ ch /\ th ) -> ta ) $= ( w3a simp1 simp3 syl3anc ) ACDHABDEACDIFACDJGK $.
$}
${
syl3anl1.1 $e |- ( ph -> ps ) $.
syl3anl1.2 $e |- ( ( ( ps /\ ch /\ th ) /\ ta ) -> et ) $.
syl3anl1 $p |- ( ( ( ph /\ ch /\ th ) /\ ta ) -> et ) $= ( w3a 3anim1i sylan ) ACDIBCDIEFABCDGJHK $.
$}
${
syl3anl2.1 $e |- ( ph -> ch ) $.
syl3anl2.2 $e |- ( ( ( ps /\ ch /\ th ) /\ ta ) -> et ) $.
syl3anl2 $p |- ( ( ( ps /\ ph /\ th ) /\ ta ) -> et ) $= ( w3a 3anim2i sylan ) BADIBCDIEFACBDGJHK $.
$}
${
syl3anl3.1 $e |- ( ph -> th ) $.
syl3anl3.2 $e |- ( ( ( ps /\ ch /\ th ) /\ ta ) -> et ) $.
syl3anl3 $p |- ( ( ( ps /\ ch /\ ph ) /\ ta ) -> et ) $= ( w3a 3anim3i sylan ) BCAIBCDIEFADBCGJHK $.
$}
${
syl3anl.1 $e |- ( ph -> ps ) $.
syl3anl.2 $e |- ( ch -> th ) $.
syl3anl.3 $e |- ( ta -> et ) $.
syl3anl.4 $e |- ( ( ( ps /\ th /\ et ) /\ ze ) -> si ) $.
syl3anl $p |- ( ( ( ph /\ ch /\ ta ) /\ ze ) -> si ) $= ( w3a 3anim123i sylan ) ACEMBDFMGHABCDEFIJKNLO $.
$}
${
syl3anr1.1 $e |- ( ph -> ps ) $.
syl3anr1.2 $e |- ( ( ch /\ ( ps /\ th /\ ta ) ) -> et ) $.
syl3anr1 $p |- ( ( ch /\ ( ph /\ th /\ ta ) ) -> et ) $= ( w3a 3anim1i sylan2 ) ADEICBDEIFABDEGJHK $.
$}
${
syl3anr2.1 $e |- ( ph -> th ) $.
syl3anr2.2 $e |- ( ( ch /\ ( ps /\ th /\ ta ) ) -> et ) $.
syl3anr2 $p |- ( ( ch /\ ( ps /\ ph /\ ta ) ) -> et ) $= ( w3a 3anim2i sylan2 ) BAEICBDEIFADBEGJHK $.
$}
${
syl3anr3.1 $e |- ( ph -> ta ) $.
syl3anr3.2 $e |- ( ( ch /\ ( ps /\ th /\ ta ) ) -> et ) $.
syl3anr3 $p |- ( ( ch /\ ( ps /\ th /\ ph ) ) -> et ) $= ( w3a 3anim3i sylan2 ) BDAICBDEIFAEBDGJHK $.
$}
${
3anidm12.1 $e |- ( ( ph /\ ph /\ ps ) -> ch ) $.
3anidm12 $p |- ( ( ph /\ ps ) -> ch ) $= ( 3expib anabsi5 ) ABCAABCDEF $.
$}
${
3anidm13.1 $e |- ( ( ph /\ ps /\ ph ) -> ch ) $.
3anidm13 $p |- ( ( ph /\ ps ) -> ch ) $= ( 3com23 3anidm12 ) ABCABACDEF $.
$}
${
3anidm23.1 $e |- ( ( ph /\ ps /\ ps ) -> ch ) $.
3anidm23 $p |- ( ( ph /\ ps ) -> ch ) $= ( 3expa anabss3 ) ABCABBCDEF $.
$}
${
syl2an3an.1 $e |- ( ph -> ps ) $.
syl2an3an.2 $e |- ( ph -> ch ) $.
syl2an3an.3 $e |- ( th -> ta ) $.
syl2an3an.4 $e |- ( ( ps /\ ch /\ ta ) -> et ) $.
syl2an3an $p |- ( ( ph /\ th ) -> et ) $= ( syl3an 3anidm12 ) ADFABACDEFGHIJKL $.
$}
${
syl2an23an.1 $e |- ( ph -> ps ) $.
syl2an23an.2 $e |- ( ph -> ch ) $.
syl2an23an.3 $e |- ( ( th /\ ph ) -> ta ) $.
syl2an23an.4 $e |- ( ( ps /\ ch /\ ta ) -> et ) $.
syl2an23an $p |- ( ( th /\ ph ) -> et ) $= ( wa syl2an3an anabss7 ) DAFABCDAKEFGHIJLM $.
$}
${
3ori.1 $e |- ( ph \/ ps \/ ch ) $.
3ori $p |- ( ( -. ph /\ -. ps ) -> ch ) $= ( wn wa wo ioran w3o df-3or mpbi ori sylbir ) AEBEFABGZECABHNCABCINCGDABC JKLM $.
$}
3jao $p |- ( ( ( ph -> ps ) /\ ( ch -> ps ) /\ ( th -> ps ) ) -> ( ( ph \/ ch \/ th ) -> ps ) ) $= ( wi w3o wo jao df-3or syl7bi syl6 3imp ) ABEZCBEZDBEZACDFZBEZMNACGZBEZOQEA BCHPRDGSOBACDIRBDHJKL $.
3jaob $p |- ( ( ( ph \/ ch \/ th ) -> ps ) <-> ( ( ph -> ps ) /\ ( ch -> ps ) /\ ( th -> ps ) ) ) $= ( wo wi wa w3o w3a pm5.53 df-3or imbi1i df-3an 3bitr4i ) ACEDEZBFABFZCBFZGD BFZGACDHZBFPQRIACDBJSOBACDKLPQRMN $.
${
3jaoi.1 $e |- ( ph -> ps ) $.
3jaoi.2 $e |- ( ch -> ps ) $.
3jaoi.3 $e |- ( th -> ps ) $.
3jaoi $p |- ( ( ph \/ ch \/ th ) -> ps ) $= ( w3o wi 3jaob mpbir3an ) ACDHBIABICBIDBIEFGABCDJK $.
3jaoiOLD $p |- ( ( ph \/ ch \/ th ) -> ps ) $= ( wi w3a w3o 3pm3.2i 3jao ax-mp ) ABHZCBHZDBHZIACDJBHNOPEFGKABCDLM $.
$}
${
3jaod.1 $e |- ( ph -> ( ps -> ch ) ) $.
3jaod.2 $e |- ( ph -> ( th -> ch ) ) $.
3jaod.3 $e |- ( ph -> ( ta -> ch ) ) $.
3jaod $p |- ( ph -> ( ( ps \/ th \/ ta ) -> ch ) ) $= ( wi w3o 3jao syl3anc ) ABCIDCIECIBDEJCIFGHBCDEKL $.
$}
${
3jaoian.1 $e |- ( ( ph /\ ps ) -> ch ) $.
3jaoian.2 $e |- ( ( th /\ ps ) -> ch ) $.
3jaoian.3 $e |- ( ( ta /\ ps ) -> ch ) $.
3jaoian $p |- ( ( ( ph \/ th \/ ta ) /\ ps ) -> ch ) $= ( w3o wi ex 3jaoi imp ) ADEIBCABCJDEABCFKDBCGKEBCHKLM $.
$}
${
3jaodan.1 $e |- ( ( ph /\ ps ) -> ch ) $.
3jaodan.2 $e |- ( ( ph /\ th ) -> ch ) $.
3jaodan.3 $e |- ( ( ph /\ ta ) -> ch ) $.
3jaodan $p |- ( ( ph /\ ( ps \/ th \/ ta ) ) -> ch ) $= ( w3o ex 3jaod imp ) ABDEICABCDEABCFJADCGJAECHJKL $.
$}
${
mpjao3dan.1 $e |- ( ( ph /\ ps ) -> ch ) $.
mpjao3dan.2 $e |- ( ( ph /\ th ) -> ch ) $.
mpjao3dan.3 $e |- ( ( ph /\ ta ) -> ch ) $.
mpjao3dan.4 $e |- ( ph -> ( ps \/ th \/ ta ) ) $.
mpjao3dan $p |- ( ph -> ch ) $= ( w3o 3jaodan mpdan ) ABDEJCIABCDEFGHKL $.
$}
${
3jaao.1 $e |- ( ph -> ( ps -> ch ) ) $.
3jaao.2 $e |- ( th -> ( ta -> ch ) ) $.
3jaao.3 $e |- ( et -> ( ze -> ch ) ) $.
3jaao $p |- ( ( ph /\ th /\ et ) -> ( ( ps \/ ta \/ ze ) -> ch ) ) $= ( wi w3o 3jao syl3an ) ABCKDECKFGCKBEGLCKHIJBCEGMN $.
3jaaoOLD $p |- ( ( ph /\ th /\ et ) -> ( ( ps \/ ta \/ ze ) -> ch ) ) $= ( w3a wi 3ad2ant1 3ad2ant2 3ad2ant3 3jaod ) ADFKBCEGADBCLFHMDAECLFINFAGCL DJOP $.
$}
${
syl3an9b.1 $e |- ( ph -> ( ps <-> ch ) ) $.
syl3an9b.2 $e |- ( th -> ( ch <-> ta ) ) $.
syl3an9b.3 $e |- ( et -> ( ta <-> ze ) ) $.
syl3an9b $p |- ( ( ph /\ th /\ et ) -> ( ps <-> ze ) ) $= ( wb wa sylan9bb 3impa ) ADFBGKADLBEFGABCDEHIMJMN $.
$}
${
bi3d.1 $e |- ( ph -> ( ps <-> ch ) ) $.
bi3d.2 $e |- ( ph -> ( th <-> ta ) ) $.
bi3d.3 $e |- ( ph -> ( et <-> ze ) ) $.
3orbi123d $p |- ( ph -> ( ( ps \/ th \/ et ) <-> ( ch \/ ta \/ ze ) ) ) $= ( wo w3o orbi12d df-3or 3bitr4g ) ABDKZFKCEKZGKBDFLCEGLAPQFGABCDEHIMJMBDF NCEGNO $.
3anbi123d $p |- ( ph -> ( ( ps /\ th /\ et ) <-> ( ch /\ ta /\ ze ) ) ) $= ( wa w3a anbi12d df-3an 3bitr4g ) ABDKZFKCEKZGKBDFLCEGLAPQFGABCDEHIMJMBDF NCEGNO $.
$}
${
3anbi12d.1 $e |- ( ph -> ( ps <-> ch ) ) $.
3anbi12d.2 $e |- ( ph -> ( th <-> ta ) ) $.
3anbi12d $p |- ( ph -> ( ( ps /\ th /\ et ) <-> ( ch /\ ta /\ et ) ) ) $= ( biidd 3anbi123d ) ABCDEFFGHAFIJ $.
3anbi13d $p |- ( ph -> ( ( ps /\ et /\ th ) <-> ( ch /\ et /\ ta ) ) ) $= ( biidd 3anbi123d ) ABCFFDEGAFIHJ $.
3anbi23d $p |- ( ph -> ( ( et /\ ps /\ th ) <-> ( et /\ ch /\ ta ) ) ) $= ( biidd 3anbi123d ) AFFBCDEAFIGHJ $.
$}
${
3anbi1d.1 $e |- ( ph -> ( ps <-> ch ) ) $.
3anbi1d $p |- ( ph -> ( ( ps /\ th /\ ta ) <-> ( ch /\ th /\ ta ) ) ) $= ( biidd 3anbi12d ) ABCDDEFADGH $.
3anbi2d $p |- ( ph -> ( ( th /\ ps /\ ta ) <-> ( th /\ ch /\ ta ) ) ) $= ( biidd 3anbi12d ) ADDBCEADGFH $.
3anbi3d $p |- ( ph -> ( ( th /\ ta /\ ps ) <-> ( th /\ ta /\ ch ) ) ) $= ( biidd 3anbi13d ) ADDBCEADGFH $.
$}
${
3anim123d.1 $e |- ( ph -> ( ps -> ch ) ) $.
3anim123d.2 $e |- ( ph -> ( th -> ta ) ) $.
3anim123d.3 $e |- ( ph -> ( et -> ze ) ) $.
3anim123d $p |- ( ph -> ( ( ps /\ th /\ et ) -> ( ch /\ ta /\ ze ) ) ) $= ( wa w3a anim12d df-3an 3imtr4g ) ABDKZFKCEKZGKBDFLCEGLAPQFGABCDEHIMJMBDF NCEGNO $.
3orim123d $p |- ( ph -> ( ( ps \/ th \/ et ) -> ( ch \/ ta \/ ze ) ) ) $= ( wo w3o orim12d df-3or 3imtr4g ) ABDKZFKCEKZGKBDFLCEGLAPQFGABCDEHIMJMBDF NCEGNO $.
$}
${
3orim123da.1 $e |- ( ph -> ( ps \/ th \/ et ) ) $.
3orim123da.2 $e |- ( ( ph /\ ps ) -> ch ) $.
3orim123da.3 $e |- ( ( ph /\ th ) -> ta ) $.
3orim123da.4 $e |- ( ( ph /\ et ) -> ze ) $.
3orim123da $p |- ( ph -> ( ch \/ ta \/ ze ) ) $= ( w3o ex 3orim123d mpd ) ABDFLCEGLHABCDEFGABCIMADEJMAFGKMNO $.
$}
an6 $p |- ( ( ( ph /\ ps /\ ch ) /\ ( th /\ ta /\ et ) ) <-> ( ( ph /\ th ) /\ ( ps /\ ta ) /\ ( ch /\ et ) ) ) $= ( wa w3a an4 bianbi df-3an anbi12i 3bitr4i ) ABGZCGZDEGZFGZGZADGZBEGZGZCFGZ GABCHZDEFHZGSTUBHRNPGUBUANCPFIABDEIJUCOUDQABCKDEFKLSTUBKM $.
3an6 $p |- ( ( ( ph /\ ps ) /\ ( ch /\ th ) /\ ( ta /\ et ) ) <-> ( ( ph /\ ch /\ ta ) /\ ( ps /\ th /\ et ) ) ) $= ( w3a wa an6 bicomi ) ACEGBDFGHABHCDHEFHGACEBDFIJ $.
3or6 $p |- ( ( ( ph \/ ps ) \/ ( ch \/ th ) \/ ( ta \/ et ) ) <-> ( ( ph \/ ch \/ ta ) \/ ( ps \/ th \/ et ) ) ) $= ( wo w3o or4 orbi1i bitr2i df-3or orbi12i 3bitr4i ) ABGZCDGZGZEFGZGZACGZEGZ BDGZFGZGZOPRHACEHZBDFHZGUDTUBGZRGSTEUBFIUGQRACBDIJKOPRLUEUAUFUCACELBDFLMN $.
${
mp3an1.1 $e |- ph $.
mp3an1.2 $e |- ( ( ph /\ ps /\ ch ) -> th ) $.
mp3an1 $p |- ( ( ps /\ ch ) -> th ) $= ( wa 3expb mpan ) ABCGDEABCDFHI $.
$}
${
mp3an2.1 $e |- ps $.
mp3an2.2 $e |- ( ( ph /\ ps /\ ch ) -> th ) $.
mp3an2 $p |- ( ( ph /\ ch ) -> th ) $= ( 3expa mpanl2 ) ABCDEABCDFGH $.
$}
${
mp3an3.1 $e |- ch $.
mp3an3.2 $e |- ( ( ph /\ ps /\ ch ) -> th ) $.
mp3an3 $p |- ( ( ph /\ ps ) -> th ) $= ( wa 3expia mpi ) ABGCDEABCDFHI $.
$}
${
mp3an12.1 $e |- ph $.
mp3an12.2 $e |- ps $.
mp3an12.3 $e |- ( ( ph /\ ps /\ ch ) -> th ) $.
mp3an12 $p |- ( ch -> th ) $= ( mp3an1 mpan ) BCDFABCDEGHI $.
$}
${
mp3an13.1 $e |- ph $.
mp3an13.2 $e |- ch $.
mp3an13.3 $e |- ( ( ph /\ ps /\ ch ) -> th ) $.
mp3an13 $p |- ( ps -> th ) $= ( mp3an3 mpan ) ABDEABCDFGHI $.
$}
${
mp3an23.1 $e |- ps $.
mp3an23.2 $e |- ch $.
mp3an23.3 $e |- ( ( ph /\ ps /\ ch ) -> th ) $.
mp3an23 $p |- ( ph -> th ) $= ( mp3an3 mpan2 ) ABDEABCDFGHI $.
$}
${
mp3an1i.1 $e |- ps $.
mp3an1i.2 $e |- ( ph -> ( ( ps /\ ch /\ th ) -> ta ) ) $.
mp3an1i $p |- ( ph -> ( ( ch /\ th ) -> ta ) ) $= ( wa wi w3a com12 mp3an1 ) CDHAEBCDAEIFABCDJEGKLK $.
$}
${
mp3anl1.1 $e |- ph $.
mp3anl1.2 $e |- ( ( ( ph /\ ps /\ ch ) /\ th ) -> ta ) $.
mp3anl1 $p |- ( ( ( ps /\ ch ) /\ th ) -> ta ) $= ( wa wi w3a ex mp3an1 imp ) BCHDEABCDEIFABCJDEGKLM $.
$}
${
mp3anl2.1 $e |- ps $.
mp3anl2.2 $e |- ( ( ( ph /\ ps /\ ch ) /\ th ) -> ta ) $.
mp3anl2 $p |- ( ( ( ph /\ ch ) /\ th ) -> ta ) $= ( wa wi w3a ex mp3an2 imp ) ACHDEABCDEIFABCJDEGKLM $.
$}
${
mp3anl3.1 $e |- ch $.
mp3anl3.2 $e |- ( ( ( ph /\ ps /\ ch ) /\ th ) -> ta ) $.
mp3anl3 $p |- ( ( ( ph /\ ps ) /\ th ) -> ta ) $= ( wa wi w3a ex mp3an3 imp ) ABHDEABCDEIFABCJDEGKLM $.
$}
${
mp3anr1.1 $e |- ps $.
mp3anr1.2 $e |- ( ( ph /\ ( ps /\ ch /\ th ) ) -> ta ) $.
mp3anr1 $p |- ( ( ph /\ ( ch /\ th ) ) -> ta ) $= ( wa w3a ancoms mp3anl1 ) CDHAEBCDAEFABCDIEGJKJ $.
$}
${
mp3anr2.1 $e |- ch $.
mp3anr2.2 $e |- ( ( ph /\ ( ps /\ ch /\ th ) ) -> ta ) $.
mp3anr2 $p |- ( ( ph /\ ( ps /\ th ) ) -> ta ) $= ( wa w3a ancoms mp3anl2 ) BDHAEBCDAEFABCDIEGJKJ $.
$}
${
mp3anr3.1 $e |- th $.
mp3anr3.2 $e |- ( ( ph /\ ( ps /\ ch /\ th ) ) -> ta ) $.
mp3anr3 $p |- ( ( ph /\ ( ps /\ ch ) ) -> ta ) $= ( wa w3a ancoms mp3anl3 ) BCHAEBCDAEFABCDIEGJKJ $.
$}
${
mp3an.1 $e |- ph $.
mp3an.2 $e |- ps $.
mp3an.3 $e |- ch $.
mp3an.4 $e |- ( ( ph /\ ps /\ ch ) -> th ) $.
mp3an $p |- th $= ( mp3an1 mp2an ) BCDFGABCDEHIJ $.
$}
${
mpd3an3.2 $e |- ( ( ph /\ ps ) -> ch ) $.
mpd3an3.3 $e |- ( ( ph /\ ps /\ ch ) -> th ) $.
mpd3an3 $p |- ( ( ph /\ ps ) -> th ) $= ( wa 3expa mpdan ) ABGCDEABCDFHI $.
$}
${
mpd3an23.1 $e |- ( ph -> ps ) $.
mpd3an23.2 $e |- ( ph -> ch ) $.
mpd3an23.3 $e |- ( ( ph /\ ps /\ ch ) -> th ) $.
mpd3an23 $p |- ( ph -> th ) $= ( id syl3anc ) AABCDAHEFGI $.
$}
${
mp3and.1 $e |- ( ph -> ps ) $.
mp3and.2 $e |- ( ph -> ch ) $.
mp3and.3 $e |- ( ph -> th ) $.
mp3and.4 $e |- ( ph -> ( ( ps /\ ch /\ th ) -> ta ) ) $.
mp3and $p |- ( ph -> ta ) $= ( w3a 3jca mpd ) ABCDJEABCDFGHKIL $.
$}
${
mp3an12i.1 $e |- ph $.
mp3an12i.2 $e |- ps $.
mp3an12i.3 $e |- ( ch -> th ) $.
mp3an12i.4 $e |- ( ( ph /\ ps /\ th ) -> ta ) $.
mp3an12i $p |- ( ch -> ta ) $= ( mp3an12 syl ) CDEHABDEFGIJK $.
$}
${
mp3an2i.1 $e |- ph $.
mp3an2i.2 $e |- ( ps -> ch ) $.
mp3an2i.3 $e |- ( ps -> th ) $.
mp3an2i.4 $e |- ( ( ph /\ ch /\ th ) -> ta ) $.
mp3an2i $p |- ( ps -> ta ) $= ( mp3an1 syl2anc ) BCDEGHACDEFIJK $.
$}
${
mp3an3an.1 $e |- ph $.
mp3an3an.2 $e |- ( ps -> ch ) $.
mp3an3an.3 $e |- ( th -> ta ) $.
mp3an3an.4 $e |- ( ( ph /\ ch /\ ta ) -> et ) $.
mp3an3an $p |- ( ( ps /\ th ) -> et ) $= ( mp3an1 syl2an ) BCEFDHIACEFGJKL $.
$}
${
mp3an2ani.1 $e |- ph $.
mp3an2ani.2 $e |- ( ps -> ch ) $.
mp3an2ani.3 $e |- ( ( ps /\ th ) -> ta ) $.
mp3an2ani.4 $e |- ( ( ph /\ ch /\ ta ) -> et ) $.
mp3an2ani $p |- ( ( ps /\ th ) -> et ) $= ( wa mp3an3an anabss5 ) BDFABCBDKEFGHIJLM $.
$}
${
biimp3a.1 $e |- ( ( ph /\ ps ) -> ( ch <-> th ) ) $.
biimp3a $p |- ( ( ph /\ ps /\ ch ) -> th ) $= ( wa biimpa 3impa ) ABCDABFCDEGH $.
biimp3ar $p |- ( ( ph /\ ps /\ th ) -> ch ) $= ( exbiri 3imp ) ABDCABCDEFG $.
$}
${
3anandis.1 $e |- ( ( ( ph /\ ps ) /\ ( ph /\ ch ) /\ ( ph /\ th ) ) -> ta ) $.
3anandis $p |- ( ( ph /\ ( ps /\ ch /\ th ) ) -> ta ) $= ( w3a wa simpl simpr1 simpr2 simpr3 syl222anc ) ABCDGZHABACADEANIZABCDJOA BCDKOABCDLFM $.
$}
${
3anandirs.1 $e |- ( ( ( ph /\ th ) /\ ( ps /\ th ) /\ ( ch /\ th ) ) -> ta ) $.
3anandirs $p |- ( ( ( ph /\ ps /\ ch ) /\ th ) -> ta ) $= ( w3a wa simpl1 simpr simpl2 simpl3 syl222anc ) ABCGZDHADBDCDEABCDINDJZAB CDKOABCDLOFM $.
$}
${
ecase13d.1 $e |- ( ph -> -. ch ) $.
ecase13d.2 $e |- ( ph -> -. th ) $.
ecase13d.3 $e |- ( ph -> ( ch \/ ps \/ th ) ) $.
ecase13d $p |- ( ph -> ps ) $= ( wn wo w3o wi 3orass df-or bitri sylib mpd olcnd ) ABDACHZBDIZEACBDJZRSK ZGTCSIUACBDLCSMNOPFQ $.
$}
${
ecase23d.1 $e |- ( ph -> -. ch ) $.
ecase23d.2 $e |- ( ph -> -. th ) $.
ecase23d.3 $e |- ( ph -> ( ps \/ ch \/ th ) ) $.
ecase23d $p |- ( ph -> ps ) $= ( wo w3o 3orass sylib wn ioran sylanbrc olcnd ) ABCDHZABCDIBPHGBCDJKACLDL PLEFCDMNO $.
$}
${
ecase33d.1 $e |- ( ph -> -. ps ) $.
ecase33d.2 $e |- ( ph -> -. ch ) $.
ecase33d.3 $e |- ( ph -> ( ps \/ ch \/ th ) ) $.
ecase33d $p |- ( ph -> th ) $= ( wo w3o df-3or sylib wn ioran sylanbrc orcnd ) ABCHZDABCDIPDHGBCDJKABLCL PLEFBCMNO $.
$}
${
3ecase.1 $e |- ( -. ph -> th ) $.
3ecase.2 $e |- ( -. ps -> th ) $.
3ecase.3 $e |- ( -. ch -> th ) $.
3ecase.4 $e |- ( ( ph /\ ps /\ ch ) -> th ) $.
3ecase $p |- th $= ( wi 3exp wn 2a1d pm2.61i pm2.61nii ) BCDABCDIIABCDHJAKDBCELMFGN $.
$}
${
3biorfd.1 $e |- ( ph -> -. th ) $.
3bior1fd $p |- ( ph -> ( ( ch \/ ps ) <-> ( th \/ ch \/ ps ) ) ) $= ( wo w3o wn wb biorf syl 3orass bitr4di ) ACBFZDNFZDCBGADHNOIEDNJKDCBLM $.
3bior1fand $p |- ( ph -> ( ( ch \/ ps ) <-> ( ( th /\ ta ) \/ ch \/ ps ) ) ) $= ( wa intnanrd 3bior1fd ) ABCDEGADEFHI $.
3biorfd.2 $e |- ( ph -> -. ch ) $.
3bior2fd $p |- ( ph -> ( ps <-> ( th \/ ch \/ ps ) ) ) $= ( wo w3o wn wb biorf syl 3bior1fd bitrd ) ABCBGZDCBHACIBOJFCBKLABCDEMN $.
$}
${
3biantd.1 $e |- ( ph -> th ) $.
3biant1d $p |- ( ph -> ( ( ch /\ ps ) <-> ( th /\ ch /\ ps ) ) ) $= ( wa w3a biantrurd 3anass bitr4di ) ACBFZDKFDCBGADKEHDCBIJ $.
$}
${
intn3and.1 $e |- ( ph -> -. ps ) $.
intn3an1d $p |- ( ph -> -. ( ps /\ ch /\ th ) ) $= ( w3a simp1 nsyl ) ABBCDFEBCDGH $.
intn3an2d $p |- ( ph -> -. ( ch /\ ps /\ th ) ) $= ( w3a simp2 nsyl ) ABCBDFECBDGH $.
intn3an3d $p |- ( ph -> -. ( ch /\ th /\ ps ) ) $= ( w3a simp3 nsyl ) ABCDBFECDBGH $.
$}
an3andi $p |- ( ( ph /\ ( ps /\ ch /\ th ) ) <-> ( ( ph /\ ps ) /\ ( ph /\ ch ) /\ ( ph /\ th ) ) ) $= ( wa w3a anandi bianbi df-3an anbi2i 3bitr4i ) ABCEZDEZEZABEZACEZEZADEZEABC DFZEOPRFNALERQALDGABCGHSMABCDIJOPRIK $.
an33rean $p |- ( ( ( ph /\ ps /\ ch ) /\ ( th /\ ta /\ et ) /\ ( ze /\ si /\ rh ) ) <-> ( ( ph /\ ta /\ rh ) /\ ( ( ps /\ th ) /\ ( et /\ si ) /\ ( ch /\ ze ) ) ) ) $= ( w3a wa 3anass 3anan12 3anrev bitri 3anbi123i anass anbi2i 3bitr4i df-3an 3an6 an42 anbi1i 3bitr3i 3bitri ) ABCJZDEFJZGHIJZJABCKZKZEDFKZKZIHGKZKZJAEI JZUIUKUMJZKUOBDKZFHKZCGKZJZKUFUJUGULUHUNABCLDEFMUHIHGJUNGHINIHGLOPAUIEUKIUM UAUPUTUOUIUKKZUMKZUQURKZUSKZUPUTVAHKZGKVCCKZGKVBVDVEVFGUIUKHKZKZUQURCKKZVEV FVHUIDURKZKVIVGVJUIDFHQRBCDURUBOUIUKHQUQURCQSUCVAHGQVCCGQUDUIUKUMTUQURUSTSR UE $.
3orel2 $p |- ( -. ps -> ( ( ph \/ ps \/ ch ) -> ( ph \/ ch ) ) ) $= ( w3o wn wo 3orcoma 3orel1 biimtrid ) ABCDBACDBEACFABCGBACHI $.
3orel3 $p |- ( -. ch -> ( ( ph \/ ps \/ ch ) -> ( ph \/ ps ) ) ) $= ( w3o wo wn df-3or orel2 biimtrid ) ABCDABEZCECFJABCGCJHI $.
3orel13 $p |- ( ( -. ph /\ -. ch ) -> ( ( ph \/ ps \/ ch ) -> ps ) ) $= ( wn w3o wo 3orel3 orel1 sylan9r ) CDABCEABFADBABCGABHI $.
${
3pm3.2ni.1 $e |- -. ph $.
3pm3.2ni.2 $e |- -. ps $.
3pm3.2ni.3 $e |- -. ch $.
3pm3.2ni $p |- -. ( ph \/ ps \/ ch ) $= ( w3o wo pm3.2ni df-3or mtbir ) ABCGABHZCHLCABDEIFIABCJK $.
$}
${
an42ds.1 $e |- ( ( ( ( ph /\ ps ) /\ ch ) /\ th ) -> ta ) $.
an42ds $p |- ( ( ( ( ph /\ th ) /\ ch ) /\ ps ) -> ta ) $= ( wa an32 anbi1i 3bitr3i sylbir ) ADGZCGBGZABGZCGDGZENDGZCGLBGZCGOMPQCABD HINDCHLBCHJFK $.
$}
$c -/\ $.
wnan $a wff ( ph -/\ ps ) $.
df-nan $a |- ( ( ph -/\ ps ) <-> -. ( ph /\ ps ) ) $.
nanan $p |- ( ( ph /\ ps ) <-> -. ( ph -/\ ps ) ) $= ( wnan wa df-nan con2bii ) ABCABDABEF $.
dfnan2 $p |- ( ( ph -/\ ps ) <-> ( ph -> -. ps ) ) $= ( wnan wa wn wi df-nan imnan bitr4i ) ABCABDEABEFABGABHI $.
nanor $p |- ( ( ph -/\ ps ) <-> ( -. ph \/ -. ps ) ) $= ( wnan wa wn wo df-nan ianor bitri ) ABCABDEAEBEFABGABHI $.
nancom $p |- ( ( ph -/\ ps ) <-> ( ps -/\ ph ) ) $= ( wn wi wnan con2b dfnan2 3bitr4i ) ABCDBACDABEBAEABFABGBAGH $.
nannan $p |- ( ( ph -/\ ( ps -/\ ch ) ) <-> ( ph -> ( ps /\ ch ) ) ) $= ( wnan wn wi wa dfnan2 nanan imbi2i bitr4i ) ABCDZDALEZFABCGZFALHNMABCIJK $.
nanim $p |- ( ( ph -> ps ) <-> ( ph -/\ ( ps -/\ ps ) ) ) $= ( wnan wa wi nannan anidmdbi bitr2i ) ABBCCABBDEABEABBFABGH $.
nannot $p |- ( -. ph <-> ( ph -/\ ph ) ) $= ( wnan wn wi dfnan2 pm4.8 bitr2i ) AABAACZDHAAEAFG $.
nanbi $p |- ( ( ph <-> ps ) <-> ( ( ph -/\ ps ) -/\ ( ( ph -/\ ph ) -/\ ( ps -/\ ps ) ) ) ) $= ( wb wnan wa wi wn dfbi3 df-nan bicomi nannot anbi12i imbi12i 3bitri nannan wo df-or bitr4i ) ABCZABDZAADZBBDZEZFZTUAUBDDSABEZAGZBGZEZPUEGZUHFUDABHUEUH QUITUHUCTUIABIJUFUAUGUBAKBKLMNTUAUBOR $.
nanbi1 $p |- ( ( ph <-> ps ) -> ( ( ph -/\ ch ) <-> ( ps -/\ ch ) ) ) $= ( wb wn wi wnan imbi1 dfnan2 3bitr4g ) ABDACEZFBKFACGBCGABKHACIBCIJ $.
nanbi2 $p |- ( ( ph <-> ps ) -> ( ( ch -/\ ph ) <-> ( ch -/\ ps ) ) ) $= ( wb wnan nanbi1 nancom 3bitr4g ) ABDACEBCECAECBEABCFCAGCBGH $.
nanbi12 $p |- ( ( ( ph <-> ps ) /\ ( ch <-> th ) ) -> ( ( ph -/\ ch ) <-> ( ps -/\ th ) ) ) $= ( wb wnan nanbi1 nanbi2 sylan9bb ) ABEACFBCFCDEBDFABCGCDBHI $.
${
nanbii.1 $e |- ( ph <-> ps ) $.
nanbi1i $p |- ( ( ph -/\ ch ) <-> ( ps -/\ ch ) ) $= ( wb wnan nanbi1 ax-mp ) ABEACFBCFEDABCGH $.
nanbi2i $p |- ( ( ch -/\ ph ) <-> ( ch -/\ ps ) ) $= ( wb wnan nanbi2 ax-mp ) ABECAFCBFEDABCGH $.
nanbi12i.2 $e |- ( ch <-> th ) $.
nanbi12i $p |- ( ( ph -/\ ch ) <-> ( ps -/\ th ) ) $= ( wb wnan nanbi12 mp2an ) ABGCDGACHBDHGEFABCDIJ $.
$}
${
nanbid.1 $e |- ( ph -> ( ps <-> ch ) ) $.
nanbi1d $p |- ( ph -> ( ( ps -/\ th ) <-> ( ch -/\ th ) ) ) $= ( wb wnan nanbi1 syl ) ABCFBDGCDGFEBCDHI $.
nanbi2d $p |- ( ph -> ( ( th -/\ ps ) <-> ( th -/\ ch ) ) ) $= ( wb wnan nanbi2 syl ) ABCFDBGDCGFEBCDHI $.
nanbi12d.2 $e |- ( ph -> ( th <-> ta ) ) $.
nanbi12d $p |- ( ph -> ( ( ps -/\ th ) <-> ( ch -/\ ta ) ) ) $= ( wb wnan nanbi12 syl2anc ) ABCHDEHBDICEIHFGBCDEJK $.
$}
nanass $p |- ( ( ph <-> ch ) <-> ( ( ( ph -/\ ps ) -/\ ch ) <-> ( ph -/\ ( ps -/\ ch ) ) ) ) $= ( wb bicom1 nanbi2 nanbi12d wa wi nannan simpr imim2i sylbi wn nanan sylbir wnan simpl nancom bitri impbid21d pm5.1im syl2imc impbii nanbi2i bibi1i bija ) ACDZCBAQZQZABCQZQZDZABQZCQZULDUHUMUHCAUIUKACEACBFGUJULUHUJULACULABCH ZIACIABCJUPCABCKLMUJCBAHZICAICBAJUQACBAKLMUAULNZAUJNZCUHURAUKHAAUKOAUKRPUSC UIHCCUIOCUIRPACUBUCUGUDUJUOULUJCUNQUOUIUNCBASUECUNSTUFT $.
$c \/_ $.
wxo $a wff ( ph \/_ ps ) $.
df-xor $a |- ( ( ph \/_ ps ) <-> -. ( ph <-> ps ) ) $.
xnor $p |- ( ( ph <-> ps ) <-> -. ( ph \/_ ps ) ) $= ( wxo wb df-xor con2bii ) ABCABDABEF $.
xorcom $p |- ( ( ph \/_ ps ) <-> ( ps \/_ ph ) ) $= ( wxo wb wn df-xor bicom xchbinx bitr4i ) ABCZBADZEBACJABDKABFABGHBAFI $.
xorass $p |- ( ( ( ph \/_ ps ) \/_ ch ) <-> ( ph \/_ ( ps \/_ ch ) ) ) $= ( wxo wb xor3 biass xnor bibi1i bibi2i 3bitr3i nbbn 3bitr2ri df-xor 3bitr4i wn ) ABDZCEPZABCDZEPZQCDASDTASPZEZQPZCEZRASFABEZCEABCEZEUDUBABCGUEUCCABHIUF UAABCHJKQCLMQCNASNO $.
excxor $p |- ( ( ph \/_ ps ) <-> ( ( ph /\ -. ps ) \/ ( -. ph /\ ps ) ) ) $= ( wxo wb wn wa wo df-xor xor ancom orbi2i 3bitri ) ABCABDEABEFZBAEZFZGMNBFZ GABHABIOPMBNJKL $.
xor2 $p |- ( ( ph \/_ ps ) <-> ( ( ph \/ ps ) /\ -. ( ph /\ ps ) ) ) $= ( wxo wb wn wo wa df-xor nbi2 bitri ) ABCABDEABFABGEGABHABIJ $.
xoror $p |- ( ( ph \/_ ps ) -> ( ph \/ ps ) ) $= ( wxo wo wa wn xor2 simplbi ) ABCABDABEFABGH $.
xornan $p |- ( ( ph \/_ ps ) -> -. ( ph /\ ps ) ) $= ( wxo wo wa wn xor2 simprbi ) ABCABDABEFABGH $.
xornan2 $p |- ( ( ph \/_ ps ) -> ( ph -/\ ps ) ) $= ( wxo wa wn wnan xornan df-nan sylibr ) ABCABDEABFABGABHI $.
xorneg2 $p |- ( ( ph \/_ -. ps ) <-> -. ( ph \/_ ps ) ) $= ( wn wxo wb df-xor pm5.18 xnor 3bitr2i ) ABCZDAJECABEABDCAJFABGABHI $.
xorneg1 $p |- ( ( -. ph \/_ ps ) <-> -. ( ph \/_ ps ) ) $= ( wn wxo xorcom xorneg2 xchbinx bitri ) ACZBDBIDZABDZCIBEJBADKBAFBAEGH $.
xorneg $p |- ( ( -. ph \/_ -. ps ) <-> ( ph \/_ ps ) ) $= ( wn wxo xorneg1 xorneg2 con2bii bitr4i ) ACBCZDAIDZCABDZAIEJKABFGH $.
${
xorbi12.1 $e |- ( ph <-> ps ) $.
xorbi12.2 $e |- ( ch <-> th ) $.
xorbi12i $p |- ( ( ph \/_ ch ) <-> ( ps \/_ th ) ) $= ( wxo wb wn df-xor bibi12i xchbinx bitr4i ) ACGZBDHZIBDGNACHOACJABCDEFKLB DJM $.
$}
${
xor12d.1 $e |- ( ph -> ( ps <-> ch ) ) $.
xor12d.2 $e |- ( ph -> ( th <-> ta ) ) $.
xorbi12d $p |- ( ph -> ( ( ps \/_ th ) <-> ( ch \/_ ta ) ) ) $= ( wb wn wxo bibi12d notbid df-xor 3bitr4g ) ABDHZICEHZIBDJCEJAOPABCDEFGKL BDMCEMN $.
$}
anxordi $p |- ( ( ph /\ ( ps \/_ ch ) ) <-> ( ( ph /\ ps ) \/_ ( ph /\ ch ) ) ) $= ( wb wn wa wxo xordi df-xor anbi2i 3bitr4i ) ABCDEZFABFZACFZDEABCGZFMNGABCH OLABCIJMNIK $.
xorexmid $p |- ( ph \/_ -. ph ) $= ( wn wxo wb pm5.19 df-xor mpbir ) AABZCAHDBAEAHFG $.
$c -\/ $.
wnor $a wff ( ph -\/ ps ) $.
df-nor $a |- ( ( ph -\/ ps ) <-> -. ( ph \/ ps ) ) $.
norcom $p |- ( ( ph -\/ ps ) <-> ( ps -\/ ph ) ) $= ( wnor wo wn df-nor orcom xchbinx bitr4i ) ABCZBADZEBACJABDKABFABGHBAFI $.
nornot $p |- ( -. ph <-> ( ph -\/ ph ) ) $= ( wnor wn wo df-nor oridm xchbinx bicomi ) AABZACIAADAAAEAFGH $.
noran $p |- ( ( ph /\ ps ) <-> ( ( ph -\/ ph ) -\/ ( ps -\/ ps ) ) ) $= ( wa wnor wo wn anor nornot orbi12i xchbinx df-nor bitr4i ) ABCZAADZBBDZEZF NODMAFZBFZEPABGQNROAHBHIJNOKL $.
noror $p |- ( ( ph \/ ps ) <-> ( ( ph -\/ ps ) -\/ ( ph -\/ ps ) ) ) $= ( wo wnor wn df-nor con2bii nornot bitri ) ABCZABDZEKKDKJABFGKHI $.
norasslem1 $p |- ( ( ( ph \/ ps ) -> ch ) <-> ( ( ph -\/ ps ) \/ ch ) ) $= ( wo wi wn wnor imor df-nor orbi1i bitr4i ) ABDZCELFZCDABGZCDLCHNMCABIJK $.
norasslem2 $p |- ( ph -> ( ps <-> ( ( ph \/ ch ) -> ps ) ) ) $= ( wo wi wb biimt orcs ) ACBACDZBEFIBGH $.
norasslem3 $p |- ( -. ph -> ( ( ps -> ch ) <-> ( ( ph \/ ps ) -> ch ) ) ) $= ( wn wo biorf imbi1d ) ADBABECABFG $.
norass $p |- ( ( ph <-> ch ) <-> ( ( ( ph -\/ ps ) -\/ ch ) <-> ( ph -\/ ( ps -\/ ch ) ) ) ) $= ( wnor wo wb wn notbi wi norasslem1 bibi12i bicom norasslem2 bibi12d bitrid impimprbi norasslem3 pm2.61i 3bitr4i df-nor norcom orbi1i orcom ) ABDZCEZAB CDZEZFZUEGZUGGZFACFZUDCDZAUFDZFUEUGHBAECIZBCEAIZFZBADZCEZUFAEZFUKUHUNURUOUS BACJBCAJKBUKUPFUKCAFBUPACLBCUNAUOBCAMBACMNOUKACIZCAIZFBGZUPACPVBUTUNVAUOBAC QBCAQNORUEURUGUSUDUQCABUAUBAUFUCKSULUIUMUJUDCTAUFTKS $.
$c A. $.
$c setvar $.
${
$v x $.
vx.wal $f setvar x $.
wal $a wff A. x ph $.
$}
$c class $.
${
$v x $.
vx.cv $f setvar x $.
cv $a class x $.
$}
$c = $.
${
$v A $.
$v B $.
cA.wceq $f class A $.
cB.wceq $f class B $.
wceq $a wff A = B $.
$}
$c T. $.
wtru $a wff T. $.
${
$v x $.
$v y $.
vx.tru $f setvar x $.
vy.tru $f setvar y $.
trujust $p |- ( ( A. x x = x -> A. x x = x ) <-> ( A. y y = y -> A. y y = y ) ) $= ( cv wceq wal monothetic ) ACZGDAEBCZHDBEF $.
df-tru $a |- ( T. <-> ( A. x x = x -> A. x x = x ) ) $.
tru $p |- T. $= ( vx.tru wtru cv wceq wal wi id df-tru mpbir ) BACZJDAEZKFKGAHI $.
$}
dftru2 $p |- ( T. <-> ( ph -> ph ) ) $= ( wtru wi tru id 2th ) BAACDAEF $.
trut $p |- ( ph <-> ( T. -> ph ) ) $= ( wtru tru a1bi ) BACD $.
${
mptru.1 $e |- ( T. -> ph ) $.
mptru $p |- ph $= ( wtru tru ax-mp ) CADBE $.
$}
tbtru $p |- ( ph <-> ( ph <-> T. ) ) $= ( wtru tru tbt ) BACD $.
${
bitru.1 $e |- ph $.
bitru $p |- ( ph <-> T. ) $= ( wtru tru 2th ) ACBDE $.
$}
trud $p |- ( ph -> T. ) $= ( wtru tru a1i ) BACD $.
truan $p |- ( ( T. /\ ph ) <-> ph ) $= ( wtru wa tru biantrur bicomi ) ABACBADEF $.
$c F. $.
wfal $a wff F. $.
df-fal $a |- ( F. <-> -. T. ) $.
fal $p |- -. F. $= ( wfal wtru wn tru notnoti df-fal mtbir ) ABCBDEFG $.
nbfal $p |- ( -. ph <-> ( ph <-> F. ) ) $= ( wfal fal nbn ) BACD $.
${
bifal.1 $e |- -. ph $.
bifal $p |- ( ph <-> F. ) $= ( wfal fal 2false ) ACBDE $.
$}
falim $p |- ( F. -> ph ) $= ( wfal fal pm2.21i ) BACD $.
falimd $p |- ( ( ph /\ F. ) -> ps ) $= ( wfal falim adantl ) CBABDE $.
dfnot $p |- ( -. ph <-> ( ph -> F. ) ) $= ( wfal wn wi wb fal mtt ax-mp ) BCACABDEFBAGH $.
${
inegd.1 $e |- ( ( ph /\ ps ) -> F. ) $.
inegd $p |- ( ph -> -. ps ) $= ( wfal wi wn ex dfnot sylibr ) ABDEBFABDCGBHI $.
$}
${
efald.1 $e |- ( ( ph /\ -. ps ) -> F. ) $.
efald $p |- ( ph -> ps ) $= ( wn inegd notnotrd ) ABABDCEF $.
$}
${
pm2.21fal.1 $e |- ( ph -> ps ) $.
pm2.21fal.2 $e |- ( ph -> -. ps ) $.
pm2.21fal $p |- ( ph -> F. ) $= ( wfal pm2.21dd ) ABECDF $.
$}
truimtru $p |- ( ( T. -> T. ) <-> T. ) $= ( wtru wi id bitru ) AABACD $.
truimfal $p |- ( ( T. -> F. ) <-> F. ) $= ( wfal wtru wi trut bicomi ) ABACADE $.
falimtru $p |- ( ( F. -> T. ) <-> T. ) $= ( wfal wtru wi trud bitru ) ABCADE $.
falimfal $p |- ( ( F. -> F. ) <-> T. ) $= ( wfal wi id bitru ) AABACD $.
nottru $p |- ( -. T. <-> F. ) $= ( wfal wtru wn df-fal bicomi ) ABCDE $.
notfal $p |- ( -. F. <-> T. ) $= ( wfal wn fal bitru ) ABCD $.
trubitru $p |- ( ( T. <-> T. ) <-> T. ) $= ( wtru wb biid bitru ) AABACD $.
falbitru $p |- ( ( F. <-> T. ) <-> F. ) $= ( wfal wtru wb tbtru bicomi ) AABCADE $.
trubifal $p |- ( ( T. <-> F. ) <-> F. ) $= ( wtru wfal wb bicom falbitru bitri ) ABCBACBABDEF $.
falbifal $p |- ( ( F. <-> F. ) <-> T. ) $= ( wfal wb biid bitru ) AABACD $.
truantru $p |- ( ( T. /\ T. ) <-> T. ) $= ( wtru anidm ) AB $.
truanfal $p |- ( ( T. /\ F. ) <-> F. ) $= ( wfal truan ) AB $.
falantru $p |- ( ( F. /\ T. ) <-> F. ) $= ( wfal wtru wa fal intnanr bifal ) ABCABDEF $.
falanfal $p |- ( ( F. /\ F. ) <-> F. ) $= ( wfal anidm ) AB $.
truortru $p |- ( ( T. \/ T. ) <-> T. ) $= ( wtru oridm ) AB $.
truorfal $p |- ( ( T. \/ F. ) <-> T. ) $= ( wtru wfal wo tru orci bitru ) ABCABDEF $.
falortru $p |- ( ( F. \/ T. ) <-> T. ) $= ( wfal wtru wo tru olci bitru ) ABCBADEF $.
falorfal $p |- ( ( F. \/ F. ) <-> F. ) $= ( wfal oridm ) AB $.
trunantru $p |- ( ( T. -/\ T. ) <-> F. ) $= ( wtru wnan wn wfal nannot nottru bitr3i ) AABACDAEFG $.
trunanfal $p |- ( ( T. -/\ F. ) <-> T. ) $= ( wtru wfal wnan wn wa df-nan truanfal xchbinx notfal bitri ) ABCZBDAKABEBA BFGHIJ $.
falnantru $p |- ( ( F. -/\ T. ) <-> T. ) $= ( wfal wtru wnan nancom trunanfal bitri ) ABCBACBABDEF $.
falnanfal $p |- ( ( F. -/\ F. ) <-> T. ) $= ( wfal wnan wn wtru nannot notfal bitr3i ) AABACDAEFG $.
truxortru $p |- ( ( T. \/_ T. ) <-> F. ) $= ( wtru wxo wn wfal wb df-xor trubitru xchbinx nottru bitri ) AABZACDKAAEAAA FGHIJ $.
truxorfal $p |- ( ( T. \/_ F. ) <-> T. ) $= ( wtru wfal wxo wn wb df-xor trubifal xchbinx notfal bitri ) ABCZBDAKABEBAB FGHIJ $.
falxortru $p |- ( ( F. \/_ T. ) <-> T. ) $= ( wfal wtru wxo xorcom truxorfal bitri ) ABCBACBABDEF $.
falxorfal $p |- ( ( F. \/_ F. ) <-> F. ) $= ( wfal wxo wtru wn wb df-xor falbifal xchbinx nottru bitri ) AABZCDAKAAECAA FGHIJ $.
trunortru $p |- ( ( T. -\/ T. ) <-> F. ) $= ( wtru wnor wn wfal wo df-nor truortru xchbinx df-fal bitr4i ) AABZACDKAAEA AAFGHIJ $.
trunorfal $p |- ( ( T. -\/ F. ) <-> F. ) $= ( wtru wfal wnor wn wo df-nor truorfal xchbinx df-fal bitr4i ) ABCZADBKABEA ABFGHIJ $.
falnortru $p |- ( ( F. -\/ T. ) <-> F. ) $= ( wfal wtru wnor norcom trunorfal bitri ) ABCBACAABDEF $.
falnorfal $p |- ( ( F. -\/ F. ) <-> T. ) $= ( wfal wnor wn wtru wo df-nor falorfal xchbinx notfal bitri ) AABZACDKAAEAA AFGHIJ $.
$c hadd $.
whad $a wff hadd ( ph , ps , ch ) $.
df-had $a |- ( hadd ( ph , ps , ch ) <-> ( ( ph \/_ ps ) \/_ ch ) ) $.
${
hadbid.1 $e |- ( ph -> ( ps <-> ch ) ) $.
hadbid.2 $e |- ( ph -> ( th <-> ta ) ) $.
hadbid.3 $e |- ( ph -> ( et <-> ze ) ) $.
hadbi123d $p |- ( ph -> ( hadd ( ps , th , et ) <-> hadd ( ch , ta , ze ) ) ) $= ( wxo whad xorbi12d df-had 3bitr4g ) ABDKZFKCEKZGKBDFLCEGLAPQFGABCDEHIMJM BDFNCEGNO $.
$}
${
hadbii.1 $e |- ( ph <-> ps ) $.
hadbii.2 $e |- ( ch <-> th ) $.
hadbii.3 $e |- ( ta <-> et ) $.
hadbi123i $p |- ( hadd ( ph , ch , ta ) <-> hadd ( ps , th , et ) ) $= ( whad wb wtru a1i hadbi123d mptru ) ACEJBDFJKLABCDEFABKLGMCDKLHMEFKLIMNO $.
$}
hadass $p |- ( hadd ( ph , ps , ch ) <-> ( ph \/_ ( ps \/_ ch ) ) ) $= ( whad wxo df-had xorass bitri ) ABCDABECEABCEEABCFABCGH $.
hadbi $p |- ( hadd ( ph , ps , ch ) <-> ( ( ph <-> ps ) <-> ch ) ) $= ( wxo wb wn whad df-xor df-had xnor bibi1i nbbn bitri 3bitr4i ) ABDZCDOCEFZ ABCGABEZCEZOCHABCIROFZCEPQSCABJKOCLMN $.
hadcoma $p |- ( hadd ( ph , ps , ch ) <-> hadd ( ps , ph , ch ) ) $= ( wb whad bicom bibi1i hadbi 3bitr4i ) ABDZCDBADZCDABCEBACEJKCABFGABCHBACHI $.
hadcomb $p |- ( hadd ( ph , ps , ch ) <-> hadd ( ph , ch , ps ) ) $= ( wxo whad biid xorcom xorbi12i hadass 3bitr4i ) ABCDZDACBDZDABCEACBEAAKLAF BCGHABCIACBIJ $.
hadrot $p |- ( hadd ( ph , ps , ch ) <-> hadd ( ps , ch , ph ) ) $= ( whad hadcoma hadcomb bitri ) ABCDBACDBCADABCEBACFG $.
hadnot $p |- ( -. hadd ( ph , ps , ch ) <-> hadd ( -. ph , -. ps , -. ch ) ) $= ( wb wn whad notbi bibi1i xor3 hadbi xchnxbir 3bitr4i ) ABDZCEZDZAEZBEZDZND ABCFZEPQNFMRNABGHMCDOSMCIABCJKPQNJL $.
had1 $p |- ( ph <-> ( hadd ( ph , ps , ch ) <-> ( ps <-> ch ) ) ) $= ( whad wb hadrot hadbi bitri birot mpbir ) AABCDZBCEZEEKLAEZEKBCADMABCFBCAG HAKLIJ $.
had0 $p |- ( -. ph <-> ( hadd ( ph , ps , ch ) <-> ( ps \/_ ch ) ) ) $= ( whad wxo wb wn hadrot df-had df-xor xor3 bitri biass mpbir bicomi ) ABCDZ BCEZFZAGZRSFPQSFZFPBCADZTABCHUAQAEZTBCAIUBQAFGTQAJQAKLLLPQSMNO $.
had1OLD $p |- ( ph -> ( hadd ( ph , ps , ch ) <-> ( ps <-> ch ) ) ) $= ( whad wb hadrot hadbi bitri biass mpbir biimpri ) ABCDZBCEZEZANAELMAEZELBC ADOABCFBCAGHLMAIJK $.
had0OLD $p |- ( -. ph -> ( hadd ( ph , ps , ch ) <-> ( ps \/_ ch ) ) ) $= ( wn whad wxo wb had1OLD hadnot xnor notbi bitr3i 3bitr4g con4bid ) ADZABCE ZBCFZOOBDZCDZERSGZPDQDZORSHABCIUABCGTBCJBCKLMN $.
hadifp $p |- ( hadd ( ph , ps , ch ) <-> if- ( ph , ( ps <-> ch ) , ( ps \/_ ch ) ) ) $= ( whad wb wxo had1 biimpi wn had0 casesifp ) AABCDZBCEZBCFZALMEABCGHAILNEAB CJHK $.
hadifpOLD $p |- ( hadd ( ph , ps , ch ) <-> if- ( ph , ( ps <-> ch ) , ( ps \/_ ch ) ) ) $= ( whad wb wxo had1OLD had0OLD casesifp ) AABCDBCEBCFABCGABCHI $.
$c cadd $.
wcad $a wff cadd ( ph , ps , ch ) $.
df-cad $a |- ( cadd ( ph , ps , ch ) <-> ( ( ph /\ ps ) \/ ( ch /\ ( ph \/_ ps ) ) ) ) $.
cador $p |- ( cadd ( ph , ps , ch ) <-> ( ( ph /\ ps ) \/ ( ph /\ ch ) \/ ( ps /\ ch ) ) ) $= ( wa wxo wo wcad w3o wn xor2 rbaib anbi1d ancom andir 3bitr3g pm5.74i df-or wi 3bitr4i df-cad 3orass ) ABDZCABEZDZFZUBACDZBCDZFZFZABCGUBUFUGHUBIZUDRUJU HRUEUIUJUDUHUJUCCDABFZCDUDUHUJUCUKCUCUKUJABJKLUCCMABCNOPUBUDQUBUHQSABCTUBUF UGUAS $.
cadan $p |- ( cadd ( ph , ps , ch ) <-> ( ( ph \/ ps ) /\ ( ph \/ ch ) /\ ( ps \/ ch ) ) ) $= ( wcad wo w3a w3o df-3or cador andi orbi1i 3bitr4i ordir ordi orcom animorl wa wi wb bitr4i pm4.72 mpbi anbi12i 3bitri df-3an ) ABCDZABEZACEZQZBCEZQZUG UHUJFUFAUJQZBCQZEZAUMEZUJUMEZQUKABQZACQZUMGUQUREZUMEUFUNUQURUMHABCIULUSUMAB CJKLAUJUMMUOUIUPUJABCNUPUMUJEZUJUJUMOUMUJRUJUTSBCCPUMUJUAUBTUCUDUGUHUJUET $.
${
cadbid.1 $e |- ( ph -> ( ps <-> ch ) ) $.
cadbid.2 $e |- ( ph -> ( th <-> ta ) ) $.
cadbid.3 $e |- ( ph -> ( et <-> ze ) ) $.
cadbi123d $p |- ( ph -> ( cadd ( ps , th , et ) <-> cadd ( ch , ta , ze ) ) ) $= ( wa wxo wo wcad anbi12d xorbi12d orbi12d df-cad 3bitr4g ) ABDKZFBDLZKZMC EKZGCELZKZMBDFNCEGNATUCUBUEABCDEHIOAFGUAUDJABCDEHIPOQBDFRCEGRS $.
$}
${
cadbii.1 $e |- ( ph <-> ps ) $.
cadbii.2 $e |- ( ch <-> th ) $.
cadbii.3 $e |- ( ta <-> et ) $.
cadbi123i $p |- ( cadd ( ph , ch , ta ) <-> cadd ( ps , th , et ) ) $= ( wcad wb wtru a1i cadbi123d mptru ) ACEJBDFJKLABCDEFABKLGMCDKLHMEFKLIMNO $.
$}
cadcoma $p |- ( cadd ( ph , ps , ch ) <-> cadd ( ps , ph , ch ) ) $= ( wa wxo wo wcad ancom xorcom anbi2i orbi12i df-cad 3bitr4i ) ABDZCABEZDZFB ADZCBAEZDZFABCGBACGNQPSABHORCABIJKABCLBACLM $.
cadcomb $p |- ( cadd ( ph , ps , ch ) <-> cadd ( ph , ch , ps ) ) $= ( wcad wo w3a cadan 3ancoma orcom 3anbi3i 3bitri bitr4i ) ABCDZACEZABEZCBEZ FZACBDMONBCEZFNORFQABCGONRHRPNOBCIJKACBGL $.
cadrot $p |- ( cadd ( ph , ps , ch ) <-> cadd ( ps , ch , ph ) ) $= ( wcad cadcoma cadcomb bitri ) ABCDBACDBCADABCEBACFG $.
cadnot $p |- ( -. cadd ( ph , ps , ch ) <-> cadd ( -. ph , -. ps , -. ch ) ) $= ( wa wn w3a wo wcad ianor 3anbi123i w3o 3ioran cador xchnxbir cadan 3bitr4i ) ABDZEZACDZEZBCDZEZFZAEZBEZGZUDCEZGZUEUGGZFABCHZEUDUEUGHRUFTUHUBUIABIACIBC IJQSUAKUCUJQSUALABCMNUDUEUGOP $.
cad11 $p |- ( ( ph /\ ps ) -> cadd ( ph , ps , ch ) ) $= ( wa wxo wo wcad orc df-cad sylibr ) ABDZKCABEDZFABCGKLHABCIJ $.
cad1 $p |- ( ch -> ( cadd ( ph , ps , ch ) <-> ( ph \/ ps ) ) ) $= ( wcad wo wa w3a cadan 3anass bitri olc jca biantrud bitr4id ) CABCDZABEZAC EZBCEZFZFZPOPQRGTABCHPQRIJCSPCQRCAKCBKLMN $.
cad0 $p |- ( -. ch -> ( cadd ( ph , ps , ch ) <-> ( ph /\ ps ) ) ) $= ( wn wcad wa wxo wo df-cad idd pm2.21 adantrd jaod biimtrid cad11 impbid1 ) CDZABCEZABFZRSCABGZFZHQSABCIQSSUAQSJQCSTCSKLMNABCOP $.
cadifp $p |- ( cadd ( ph , ps , ch ) <-> if- ( ch , ( ph \/ ps ) , ( ph /\ ps ) ) ) $= ( wcad wo wa cad1 cad0 casesifp ) CABCDABEABFABCGABCHI $.
cadtru $p |- cadd ( T. , T. , ph ) $= ( wtru wcad tru cad11 mp2an ) BBBBACDDBBAEF $.
