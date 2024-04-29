use std::str::FromStr;
use std::io::{Read,BufRead,BufReader,Result};
use std::collections::HashSet;
use regex::Regex;
use chrono::NaiveDateTime;
use postgres;

use crate::archive;
use crate::open;
use crate::man;
use crate::pkg;


struct Meta {
    filename: String,
    name: String,
    version: String,
    date: String,
    arch: Option<String>,
}


fn read_files<T: Read>(lst: T) -> Result<bool> {
    let rd = BufReader::new(lst);
    for line in rd.lines() {
        if man::ismanpath(&line?) {
            return Ok(true);
        }
    }
    Ok(false)
}


fn read_desc(rd: &mut archive::ArchiveEntry) -> Result<Option<Meta>> {
    let mut data = String::new();
    rd.take(64*1024).read_to_string(&mut data)?;

    let path = rd.path().unwrap();
    lazy_static! {
        static ref RE: Regex = Regex::new(r"\s*%([^%]+)%\s*\n\s*([^\n]+)\s*\n").unwrap();
    }

    let mut filename = None;
    let mut name = None;
    let mut version = None;
    let mut builddate = None;
    let mut arch = None;

    for kv in RE.captures_iter(&data) {
        let key = &kv[1];
        let val = kv.get(2).unwrap().as_str();
        trace!("{}: {} = {}", path, key, val);
        match key {
            "FILENAME"  => filename  = Some(val),
            "NAME"      => name      = Some(val),
            "VERSION"   => version   = Some(val),
            "BUILDDATE" => builddate = i64::from_str(val).ok(),
            "ARCH"      => arch      = Some(val),
            _ => {},
        }
    }

    if filename.is_some() && name.is_some() && version.is_some() && builddate.is_some() {
        Ok(Some(Meta {
            filename: filename.unwrap().to_string(),
            name: name.unwrap().to_string(),
            version: version.unwrap().to_string(),
            date: NaiveDateTime::from_timestamp(builddate.unwrap(), 0).format("%Y-%m-%d").to_string(),
            arch: arch.map(str::to_string),
        }))
    } else {
        warn!("Metadata missing from package description: {}", path);
        Ok(None)
    }
}


pub fn sync<T: postgres::GenericClient>(pg: &mut T, sys: i32, mirror: &str, repo: &str) {
    info!("Reading packages from {} {}", mirror, repo);

    let path = format!("{}/{}/os/x86_64/{1:}.files.tar.gz", mirror, repo);
    let path = open::Path{ path: &path, cache: true, canbelocal: false };
    let mut index = match path.open() {
        Err(e) => { error!("Can't read package index: {}", e); return },
        Ok(x) => x,
    };

    let ent = match archive::Archive::open_archive(&mut index) {
        Err(e) => { error!("Can't read package index: {}", e); return },
        Ok(x) => x,
    };

    let mut hasman = false;
    let mut meta = None;
    //let mut allpkgs = HashSet::new();
    let r = archive::walk(ent, |x| {
        if x.filetype() == archive::FileType::Directory {
            hasman = false;
            meta = None;
        } else if x.path().unwrap().ends_with("/files") {
            hasman = read_files(x)?;
        } else if x.path().unwrap().ends_with("/desc") {
            meta = read_desc(x)?;
        }

        if hasman && meta.is_some() {
            hasman = false;
            let m = meta.take().unwrap();

            let p = format!("{}/{}/os/x86_64/{}", mirror, repo, m.filename);
            pkg::pkg(pg, pkg::PkgOpt{
                force: false,
                sys: sys,
                pkg: &m.name,
                ver: &m.version,
                date: pkg::Date::Known(&m.date),
                arch: m.arch.as_ref().map(|e| &e[..]),
                file: open::Path{
                    path: &p,
                    cache: false,
                    canbelocal: false,
                },
            });
            //allpkgs.insert(m.name.into_boxed_str());
        }

        Ok(true)
    });

    if let Err(e) = r {
        error!("Error reading package index: {}", e);
    }
    //mark_dead(pg, sys, repo, allpkgs);
}

/* TODO: Dead-marking of packages is currently broken.
 * Since the removal of the repo information from the `packages` table, the approach below isn't
 * going to work anymore. Needs to be revisited... sometime.
 *
fn mark_dead<T: postgres::GenericClient>(pg: &mut T, sys: i32, repo: &str, pkgs: HashSet<Box<str>>) {
    let mut dead = Vec::new();
    for row in pg.query("SELECT id, name FROM packages WHERE system = $1 AND category = $2 AND NOT dead", &[&sys,&repo]).unwrap() {
        let id: i32 = row.get(0);
        let name: &str = row.get(1);
        if !pkgs.contains(name) {
            info!("Package not available in database anymore, marking dead; sys {} / {} / pkg {} ({})", sys, repo, id, name);
            dead.push(id);
        }
    }
    if dead.is_empty() {
        return;
    }

    let mut tr = pg.transaction().unwrap();
    let q = tr.prepare("UPDATE packages SET dead = TRUE WHERE id = $1").unwrap();
    for id in dead {
        tr.execute(&q, &[&id]).unwrap();
    }

    if let Err(e) = tr.commit() {
        error!("Error finishing transaction: {}", e);
    }
}*/
