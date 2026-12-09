/// Zero-dependency build script that embeds `assets/icon.ico` directly into
/// the Windows PE executable as a native `.rsrc` COFF object (`RT_GROUP_ICON` #1).
/// Works offline with BOTH `x86_64-pc-windows-gnu` and `x86_64-pc-windows-msvc`
/// without requiring `windres` or `rc.exe`.

use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icon.ico");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let (machine, reloc_type): (u16, u16) = match target_arch.as_str() {
        "x86_64" => (0x8664, 3),  // IMAGE_FILE_MACHINE_AMD64, IMAGE_REL_AMD64_ADDR32NB
        "x86" => (0x014C, 7),     // IMAGE_FILE_MACHINE_I386,  IMAGE_REL_I386_DIR32NB
        "aarch64" => (0xAA64, 2), // IMAGE_FILE_MACHINE_ARM64, IMAGE_REL_ARM64_ADDR32NB
        _ => return,
    };

    let ico_bytes = fs::read("assets/icon.ico").expect("failed to read assets/icon.ico");
    let obj_bytes = build_icon_coff_object(&ico_bytes, machine, reloc_type)
        .expect("invalid assets/icon.ico");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let obj_path = out_dir.join("ping_widget_icon.o");
    fs::write(&obj_path, obj_bytes).expect("failed to write icon COFF object");

    println!("cargo:rustc-link-arg-bins={}", obj_path.display());
}

fn read_u16_le(buf: &[u8], off: usize) -> Option<u16> {
    Some(u16::from_le_bytes(buf.get(off..off + 2)?.try_into().ok()?))
}

fn read_u32_le(buf: &[u8], off: usize) -> Option<u32> {
    Some(u32::from_le_bytes(buf.get(off..off + 4)?.try_into().ok()?))
}

fn push_u16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn push_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn push_dir_header(out: &mut Vec<u8>, id_entries: u16) {
    push_u32(out, 0); // Characteristics
    push_u32(out, 0); // TimeDateStamp
    push_u16(out, 0); // MajorVersion
    push_u16(out, 0); // MinorVersion
    push_u16(out, 0); // NumberOfNamedEntries
    push_u16(out, id_entries);
}

fn push_dir_entry(out: &mut Vec<u8>, id: u32, offset: u32, is_subdir: bool) {
    push_u32(out, id);
    let val = if is_subdir {
        offset | 0x8000_0000
    } else {
        offset
    };
    push_u32(out, val);
}

fn build_icon_coff_object(ico: &[u8], machine: u16, reloc_type: u16) -> Result<Vec<u8>, String> {
    if ico.len() < 6 {
        return Err("ICO header too short".into());
    }
    let reserved = read_u16_le(ico, 0).unwrap();
    let ico_type = read_u16_le(ico, 2).unwrap();
    let count = read_u16_le(ico, 4).unwrap() as usize;
    if reserved != 0 || ico_type != 1 || count == 0 {
        return Err("Invalid ICO header".into());
    }

    let mut group_icon = Vec::with_capacity(6 + count * 14);
    push_u16(&mut group_icon, 0);
    push_u16(&mut group_icon, 1);
    push_u16(&mut group_icon, count as u16);

    let mut icon_payloads: Vec<&[u8]> = Vec::with_capacity(count);
    for i in 0..count {
        let entry_off = 6 + i * 16;
        let entry = ico
            .get(entry_off..entry_off + 16)
            .ok_or_else(|| "Truncated ICONDIRENTRY".to_string())?;
        let bytes_in_res = read_u32_le(entry, 8).unwrap() as usize;
        let image_offset = read_u32_le(entry, 12).unwrap() as usize;
        let frame = ico
            .get(image_offset..image_offset + bytes_in_res)
            .ok_or_else(|| "Truncated icon image data".to_string())?;
        icon_payloads.push(frame);

        // GRPICONDIRENTRY: first 12 bytes identical to ICONDIRENTRY + 2-byte resource ID (1..=N)
        group_icon.extend_from_slice(&entry[..12]);
        push_u16(&mut group_icon, (i + 1) as u16);
    }

    // ---------------- Build `.rsrc` section ----------------
    // Resource tree layout:
    //   [0] Root dir (2 types: RT_ICON=3, RT_GROUP_ICON=14)
    //   [1] RT_ICON id dir (count entries: 1..=count)
    //   [2] RT_GROUP_ICON id dir (1 entry: 1)
    //   [3] count language dirs for RT_ICON (each 1 entry: 0x0409)
    //   [4] 1 language dir for RT_GROUP_ICON (1 entry: 0x0409)
    //   [5] (count + 1) IMAGE_RESOURCE_DATA_ENTRY records
    //   [6] Raw payload bytes (4-byte aligned)

    let root_off: u32 = 0;
    let root_size: u32 = 16 + 2 * 8;

    let icon_id_dir_off = root_off + root_size;
    let icon_id_dir_size: u32 = 16 + (count as u32) * 8;

    let group_id_dir_off = icon_id_dir_off + icon_id_dir_size;
    let group_id_dir_size: u32 = 16 + 8;

    let icon_lang_dirs_off = group_id_dir_off + group_id_dir_size;
    let icon_lang_dirs_size: u32 = (count as u32) * 24;

    let group_lang_dir_off = icon_lang_dirs_off + icon_lang_dirs_size;
    let group_lang_dir_size: u32 = 24;

    let data_entries_off = group_lang_dir_off + group_lang_dir_size;
    let total_resources = count + 1;
    let data_entries_size: u32 = (total_resources as u32) * 16;

    let payloads_start_off = (data_entries_off + data_entries_size + 3) & !3;

    // Precompute payload offsets inside `.rsrc`
    let mut payload_offsets: Vec<u32> = Vec::with_capacity(total_resources);
    let mut cursor = payloads_start_off;
    for payload in &icon_payloads {
        payload_offsets.push(cursor);
        cursor = (cursor + payload.len() as u32 + 3) & !3;
    }
    payload_offsets.push(cursor);
    let rsrc_total_size = (cursor + group_icon.len() as u32 + 3) & !3;

    let mut rsrc = Vec::with_capacity(rsrc_total_size as usize);

    // 0. Root directory (ascending IDs: RT_ICON=3, RT_GROUP_ICON=14)
    push_dir_header(&mut rsrc, 2);
    push_dir_entry(&mut rsrc, 3, icon_id_dir_off, true);
    push_dir_entry(&mut rsrc, 14, group_id_dir_off, true);

    // 1. RT_ICON ID directory
    push_dir_header(&mut rsrc, count as u16);
    for i in 0..count {
        push_dir_entry(&mut rsrc, (i + 1) as u32, icon_lang_dirs_off + (i as u32) * 24, true);
    }

    // 2. RT_GROUP_ICON ID directory (ID = 1)
    push_dir_header(&mut rsrc, 1);
    push_dir_entry(&mut rsrc, 1, group_lang_dir_off, true);

    // 3. Language directories for RT_ICON
    for i in 0..count {
        push_dir_header(&mut rsrc, 1);
        push_dir_entry(&mut rsrc, 0x0409, data_entries_off + (i as u32) * 16, false);
    }

    // 4. Language directory for RT_GROUP_ICON
    push_dir_header(&mut rsrc, 1);
    push_dir_entry(
        &mut rsrc,
        0x0409,
        data_entries_off + (count as u32) * 16,
        false,
    );

    // 5. IMAGE_RESOURCE_DATA_ENTRY records + relocations
    let mut relocs: Vec<u32> = Vec::with_capacity(total_resources);
    for (i, payload) in icon_payloads.iter().enumerate() {
        relocs.push(rsrc.len() as u32);
        push_u32(&mut rsrc, payload_offsets[i]);
        push_u32(&mut rsrc, payload.len() as u32);
        push_u32(&mut rsrc, 0); // CodePage
        push_u32(&mut rsrc, 0); // Reserved
    }
    relocs.push(rsrc.len() as u32);
    push_u32(&mut rsrc, payload_offsets[count]);
    push_u32(&mut rsrc, group_icon.len() as u32);
    push_u32(&mut rsrc, 0);
    push_u32(&mut rsrc, 0);

    // Align to payloads_start_off
    while rsrc.len() < payloads_start_off as usize {
        rsrc.push(0);
    }

    // 6. Write payloads with 4-byte alignment
    for payload in &icon_payloads {
        rsrc.extend_from_slice(payload);
        while (rsrc.len() % 4) != 0 {
            rsrc.push(0);
        }
    }
    rsrc.extend_from_slice(&group_icon);
    while (rsrc.len() % 4) != 0 {
        rsrc.push(0);
    }

    // ---------------- Build COFF Object File ----------------
    let raw_data_off: u32 = 20 + 40; // COFF header (20) + 1 section header (40)
    let relocs_off: u32 = raw_data_off + rsrc.len() as u32;
    let symtab_off: u32 = relocs_off + (relocs.len() as u32) * 10;

    let mut obj = Vec::with_capacity(symtab_off as usize + 18 + 4);

    // IMAGE_FILE_HEADER (20 bytes)
    push_u16(&mut obj, machine);
    push_u16(&mut obj, 1); // NumberOfSections
    push_u32(&mut obj, 0); // TimeDateStamp
    push_u32(&mut obj, symtab_off);
    push_u32(&mut obj, 1); // NumberOfSymbols
    push_u16(&mut obj, 0); // SizeOfOptionalHeader
    push_u16(&mut obj, 0); // Characteristics

    // IMAGE_SECTION_HEADER (40 bytes)
    obj.extend_from_slice(b".rsrc\0\0\0");
    push_u32(&mut obj, 0); // VirtualSize
    push_u32(&mut obj, 0); // VirtualAddress
    push_u32(&mut obj, rsrc.len() as u32);
    push_u32(&mut obj, raw_data_off);
    push_u32(&mut obj, relocs_off);
    push_u32(&mut obj, 0); // PointerToLinenumbers
    push_u16(&mut obj, relocs.len() as u16);
    push_u16(&mut obj, 0); // NumberOfLinenumbers
    push_u32(&mut obj, 0x4000_0040); // IMAGE_SCN_CNT_INITIALIZED_DATA | IMAGE_SCN_MEM_READ

    // Section raw data
    obj.extend_from_slice(&rsrc);

    // COFF relocations (10 bytes each)
    for va in relocs {
        push_u32(&mut obj, va); // VirtualAddress inside `.rsrc`
        push_u32(&mut obj, 0);  // SymbolTableIndex (0 = `.rsrc`)
        push_u16(&mut obj, reloc_type);
    }

    // Symbol table: 1 static section symbol for `.rsrc` (18 bytes)
    obj.extend_from_slice(b".rsrc\0\0\0");
    push_u32(&mut obj, 0); // Value
    push_u16(&mut obj, 1); // SectionNumber (1-based)
    push_u16(&mut obj, 0); // Type
    obj.push(3);           // StorageClass = IMAGE_SYM_CLASS_STATIC
    obj.push(0);           // NumberOfAuxSymbols

    // Empty string table (4-byte size = 4)
    push_u32(&mut obj, 4);

    Ok(obj)
}
