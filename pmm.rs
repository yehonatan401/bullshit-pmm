// ========================================================================= //


const NULL_IDX: u32 = u32::MAX;
const MAX_PHYS_PAGES: usize = 1048576;

#[derive(Clone, Copy)]
struct memmapEntry {
    next: u32,
    prev: u32,
    leder: u32,
    useing: usize,
    size: usize,
    is_free: bool,
    kind: u8,
    flags: usize,
}

#[inline(always)]
const fn size_from_index(index: usize) -> usize {
    index << 12
}

impl memmapEntry {
    #[inline(always)]
    const fn zeroed() -> Self {
        Self {
            next: NULL_IDX,
            prev: NULL_IDX,
            leder: NULL_IDX,
            useing: 0,
            size: 0,
            is_free: false,
            kind: 0,
            flags: 0,
        }
    }

    #[inline(always)]
    const fn new(size: usize, kind: u8, is_free: bool) -> Self {
        Self {
            next: NULL_IDX,
            prev: NULL_IDX,
            leder: NULL_IDX,
            useing: 0,
            size,
            is_free,
            kind,
            flags: 0,
        }
    }
}

// bootloder give pagenumber but now is 8 is icorrect in feture ii fix that
const pagenumber: u8 = 8;

static mut freePageArr: [Option<u32>; pagenumber] = [None; pagenumber];




macro_rules! find {
    (index, $size:expr) => {
        $size >> 12
    };

    (size, $size:expr) => {
        $size >> 12
    };

    (pageSize, $index:expr) => {
        ($index as usize) << 12
    };
}

macro_rules! allocRet {
    ($addr:expr) => {{
        let _page_i = ($addr) >> 12;
        memmap[_page_i].flags = PRESENT | WRITABLE;
        $addr as *mut usize
    }};
}

static mut bump_pointer: *mut u8 = 0x3000 as *mut u8;

static mut cake: [Option<u32>; pagenumber] = [None; pagenumber];

#[derive(Clone, Copy)]
struct freeIndexNode {
    index: u32,
    next: u32,
}

const FREE_INDEX_BUCKETS: usize = 50;
const FREE_INDEX_POOL_LEN: usize = 51200;

static mut freeIndexArr: [u32; FREE_INDEX_BUCKETS] = [NULL_IDX; FREE_INDEX_BUCKETS];
static mut freeIndexNodePool: [freeIndexNode; FREE_INDEX_POOL_LEN] =
    [freeIndexNode { index: NULL_IDX, next: NULL_IDX }; FREE_INDEX_POOL_LEN];
static mut freeIndexPoolBump: u32 = 0;

static mut memmap: [memmapEntry; MAX_PHYS_PAGES] = [memmapEntry::zeroed(); MAX_PHYS_PAGES];

pub unsafe fn pmmAlloc(size: usize) -> *mut usize {

    
    let index: u16 = find!(index, size);

        if freePageArr[index as usize] != None{
            let block = freePageArr[index as usize].unwrap();


            if memmap[block as usize].next != NULL_IDX{
                freePageArr[index as usize] = Some(memmap[block as usize].next);
                memmap[block as usize].kind = 0;
                memmap[block as usize].is_free = false;
                memmap[block as usize].size = size_from_index(index as usize);
                let block_start = (block as usize) << 12;
                return allocRet!(block_start);

            }else{
                let alloc_bucket = (index as usize).min(FREE_INDEX_BUCKETS - 1);
                let mut node_i = freeIndexArr[alloc_bucket];

                while node_i != NULL_IDX {
                    let cake_ptr = freeIndexNodePool[node_i as usize].index;
                    let index2 = find!(index, memmap[cake_ptr as usize].size) as u16;

                    if index2 < index {
                        node_i = freeIndexNodePool[node_i as usize].next;
                        continue;
                    }

                    if memmap[cake_ptr as usize].useing + size_from_index(index as usize) > memmap[cake_ptr as usize].size {
                        node_i = freeIndexNodePool[node_i as usize].next;
                        continue;
                    }

                  if cake[index2 as usize] != None {
                   
                    if memmap[cake_ptr as usize].useing >= memmap[cake_ptr as usize].size - core::mem::size_of::<memmapEntry>(){
                      if memmap[cake_ptr as usize].next != NULL_IDX{
                        cake[index2 as usize] = Some(memmap[cake_ptr as usize].next);
                        node_i = freeIndexNodePool[node_i as usize].next;
                        continue;

                      } 
                      if memmap[cake_ptr as usize].next == NULL_IDX{
                        cake[index2 as usize] = None;
                        let _nxt = freeIndexNodePool[node_i as usize].next;
                        if freeIndexArr[alloc_bucket] == node_i {
                            freeIndexArr[alloc_bucket] = _nxt;
                        } else {
                            let mut _prev = freeIndexArr[alloc_bucket];
                            while _prev != NULL_IDX && freeIndexNodePool[_prev as usize].next != node_i {
                                _prev = freeIndexNodePool[_prev as usize].next;
                            }
                            if _prev != NULL_IDX {
                                freeIndexNodePool[_prev as usize].next = _nxt;
                            }
                        }
                        freeIndexNodePool[node_i as usize].next = NULL_IDX;
                        node_i = _nxt;
                        continue;
                      }
                    }
                    
                    if (memmap[cake_ptr as usize].useing + size_from_index(index as usize)) <= memmap[cake_ptr as usize].size - core::mem::size_of::<memmapEntry>() {
                        memmap[cake_ptr as usize].useing += size_from_index(index as usize);
                        memmap[cake_ptr as usize].kind = 1;
                        memmap[cake_ptr as usize].is_free = true;
                        let block_start = (cake_ptr as usize) << 12;
                        let cake_block = (block_start + memmap[cake_ptr as usize].useing - size_from_index(index as usize)) as *mut usize;
                        let sub_i = (cake_block as usize) >> 12;
                        memmap[sub_i].leder = cake_ptr;
                        memmap[sub_i].size = size_from_index(index as usize);
                        memmap[sub_i].kind = 1;
                        memmap[sub_i].is_free = false;
                        if memmap[cake_ptr as usize].useing >= memmap[cake_ptr as usize].size - core::mem::size_of::<memmapEntry>() {
                            let _nxt = freeIndexNodePool[node_i as usize].next;
                            if freeIndexArr[alloc_bucket] == node_i {
                                freeIndexArr[alloc_bucket] = _nxt;
                            } else {
                                let mut _prev = freeIndexArr[alloc_bucket];
                                while _prev != NULL_IDX && freeIndexNodePool[_prev as usize].next != node_i {
                                    _prev = freeIndexNodePool[_prev as usize].next;
                                }
                                if _prev != NULL_IDX {
                                    freeIndexNodePool[_prev as usize].next = _nxt;
                                }
                            }
                            freeIndexNodePool[node_i as usize].next = NULL_IDX;
                        }
                        return allocRet!(cake_block as usize);
                    }

                    node_i = freeIndexNodePool[node_i as usize].next;

                  }else {
                    cake[index2 as usize] = Some(cake_ptr);
                    continue;
                  }
                }
                
                
            }
            freePageArr[index as usize] = None;
            memmap[block as usize].kind = 0;
            memmap[block as usize].is_free = false;
            memmap[block as usize].size = size_from_index(index as usize);
            let block_start = (block as usize) << 12;
            return allocRet!(block_start);
        }   
        if freePageArr[index as usize] == None{
          
          if index <= pagenumber {
            let mut index2: u8 = index + 1;
          
            while index2 < pagenumber  {
          
                if freePageArr[index2 as usize] == None{
                    index2 += 1;

                }else{
                    if cake[index2 as usize] != None{

                        let alloc_bucket = (index2 as usize).min(FREE_INDEX_BUCKETS - 1);
                        let mut node_i = freeIndexArr[alloc_bucket];

                        while node_i != NULL_IDX {
                            let cake_ptr = freeIndexNodePool[node_i as usize].index;

                            if memmap[cake_ptr as usize].useing + size_from_index(index as usize) > memmap[cake_ptr as usize].size {
                                node_i = freeIndexNodePool[node_i as usize].next;
                                continue;
                            }

                        if (memmap[cake_ptr as usize].useing + size_from_index(index as usize)) <= memmap[cake_ptr as usize].size - core::mem::size_of::<memmapEntry>() {
  
                            memmap[cake_ptr as usize].useing += size_from_index(index as usize);
                            memmap[cake_ptr as usize].kind = 1;
                            let block_start = (cake_ptr as usize) << 12;
                            let cake_block = (block_start + memmap[cake_ptr as usize].useing - size_from_index(index as usize)) as *mut usize;
                            let sub_i = (cake_block as usize) >> 12;
                            memmap[sub_i].leder = cake_ptr;
                            memmap[sub_i].size = size_from_index(index as usize);
                            memmap[sub_i].kind = 1;
                            memmap[sub_i].is_free = false;
                            if memmap[cake_ptr as usize].useing >= memmap[cake_ptr as usize].size - core::mem::size_of::<memmapEntry>() {
                                let _nxt = freeIndexNodePool[node_i as usize].next;
                                if freeIndexArr[alloc_bucket] == node_i {
                                    freeIndexArr[alloc_bucket] = _nxt;
                                } else {
                                    let mut _prev = freeIndexArr[alloc_bucket];
                                    while _prev != NULL_IDX && freeIndexNodePool[_prev as usize].next != node_i {
                                        _prev = freeIndexNodePool[_prev as usize].next;
                                    }
                                    if _prev != NULL_IDX {
                                        freeIndexNodePool[_prev as usize].next = _nxt;
                                    }
                                }
                                freeIndexNodePool[node_i as usize].next = NULL_IDX;
                            }
                            return allocRet!(cake_block as usize);

                        }

                            node_i = freeIndexNodePool[node_i as usize].next;
                        }

                        let cake_ptr = cake[index2 as usize].unwrap();
                        if (memmap[cake_ptr as usize].useing + size_from_index(index as usize)) <= memmap[cake_ptr as usize].size - core::mem::size_of::<memmapEntry>() {
  
                            memmap[cake_ptr as usize].useing += size_from_index(index as usize);
                            memmap[cake_ptr as usize].kind = 1;
                            let block_start = (cake_ptr as usize) << 12;
                            let cake_block = (block_start + memmap[cake_ptr as usize].useing - size_from_index(index as usize)) as *mut usize;
                            let sub_i = (cake_block as usize) >> 12;
                            memmap[sub_i].leder = cake_ptr;
                            memmap[sub_i].size = size_from_index(index as usize);
                            memmap[sub_i].kind = 1;
                            memmap[sub_i].is_free = false;
                            return allocRet!(cake_block as usize);

                        }else{

                        let cake_ptr = cake[index2 as usize].unwrap();

                        cake[index2 as usize] = freePageArr[index2 as usize];
                        let block = freePageArr[index2 as usize].unwrap();
                        let cake_ptr2 = cake[index2 as usize].unwrap();

                        if memmap[block as usize].next != NULL_IDX{
                            freePageArr[index2 as usize] = Some(memmap[block as usize].next); 
    
                        }else{ 
                            freePageArr[index2 as usize] = None;
                        }

                        memmap[cake_ptr2 as usize] = memmapEntry::new(find!(pageSize, index2), 1, true);
                        memmap[cake_ptr2 as usize].next = cake_ptr;
                        memmap[cake_ptr as usize].prev = cake_ptr2;
                        memmap[cake_ptr2 as usize].useing = size_from_index(index as usize);
                        let cake_start = (cake_ptr2 as usize) << 12;
                        memmap[cake_start >> 12].leder = cake_ptr2;
                        return allocRet!(cake_start);

                     }

                    }
                    let block = freePageArr[index2 as usize].unwrap();

                    if memmap[block as usize].next != NULL_IDX{
                        freePageArr[index2 as usize] = Some(memmap[block as usize].next); 

                    }else{ 
                        freePageArr[index2 as usize] = None;
                    }
 
                    let new_cake = block;
                    cake[index2 as usize] = Some(new_cake);
                    memmap[new_cake as usize] = memmapEntry::new(find!(pageSize, index2), 1, true);
                    memmap[new_cake as usize].useing = size_from_index(index as usize);

                    let cake_start2 = (new_cake as usize) << 12;
                    memmap[cake_start2 >> 12].leder = new_cake;
                    let _fi_b = ((new_cake as usize) * FREE_INDEX_BUCKETS / MAX_PHYS_PAGES).min(FREE_INDEX_BUCKETS - 1);
                    if freeIndexPoolBump < FREE_INDEX_POOL_LEN as u32 {
                        let _fi_n = freeIndexPoolBump;
                        freeIndexPoolBump += 1;
                        freeIndexNodePool[_fi_n as usize].index = new_cake;
                        freeIndexNodePool[_fi_n as usize].next = freeIndexArr[_fi_b];
                        freeIndexArr[_fi_b] = _fi_n;
                    }
                    return allocRet!(cake_start2);
                }   
                

            }

            if index2 >= pagenumber{
                let alloc_size = size_from_index(index as usize);
                let pages = alloc_size >> 12;
                bump_pointer = bump_pointer.add(alloc_size);
                let bump_start = bump_pointer as usize - alloc_size;
                let base_page = bump_start >> 12;
                if base_page + pages > MAX_PHYS_PAGES {
                    panic!("oh no you no have memory");
                }
                for p in 0..pages {
                    let pi = base_page + p;
                    memmap[pi].is_free = false;
                    memmap[pi].kind = 0;
                }
                memmap[base_page].size = alloc_size;
                return allocRet!(bump_start);
            }
          }
        }
    
    panic!("oh no you no have memory");

}


macro_rules! merge {

    ($ptr:expr, $neighbor_pages:expr) => {
                let mblock = $ptr;
                let np = $neighbor_pages;
                let _size = memmap[mblock].size + memmap[mblock + np].size;
                memmap[mblock] = memmapEntry::new(_size, 0, true);
                let mindex = find!(index, _size);
                memmap[mblock].next = freePageArr[mindex as usize].unwrap_or(NULL_IDX);
                if let Some(old) = freePageArr[mindex as usize] {
                    memmap[old as usize].prev = mblock as u32;
                }
                freePageArr[mindex as usize] = Some(mblock as u32);
    }


    (ck , $ptr:expr, $cb:expr) =>  {
        let _psz = memmap[$ptr].size;
        let _csz = memmap[$cb].size;
        pullOut!(cKchain, $ptr);
        let mcake = $cb;
        memmap[mcake] = memmapEntry::new(_psz + _csz, 1, true);
        let mindex = find!(index, memmap[mcake].size);
        memmap[mcake].next = cake[mindex as usize].unwrap_or(NULL_IDX);
        if let Some(old) = cake[mindex as usize] {
            memmap[old as usize].prev = mcake as u32;
        }
        cake[mindex as usize] = Some(mcake as u32);
        let _fi_b = ((mcake as usize) * FREE_INDEX_BUCKETS / MAX_PHYS_PAGES).min(FREE_INDEX_BUCKETS - 1);
        if freeIndexPoolBump < FREE_INDEX_POOL_LEN as u32 {
            let _fi_n = freeIndexPoolBump;
            freeIndexPoolBump += 1;
            freeIndexNodePool[_fi_n as usize].index = mcake as u32;
            freeIndexNodePool[_fi_n as usize].next = freeIndexArr[_fi_b];
            freeIndexArr[_fi_b] = _fi_n;
        }
    }
} 


macro_rules! pullOut {

    (cKchain, $ptr:expr) => {
        let i = find!(index, memmap[$ptr as usize].size);
        if memmap[$ptr as usize].prev != NULL_IDX {
            memmap[memmap[$ptr as usize].prev as usize].next = memmap[$ptr as usize].next;
        } else {
            cake[i as usize] = if memmap[$ptr as usize].next != NULL_IDX { Some(memmap[$ptr as usize].next) } else { None };
        }
        if memmap[$ptr as usize].next != NULL_IDX {
            memmap[memmap[$ptr as usize].next as usize].prev = memmap[$ptr as usize].prev;
        }
    }

    (fBchain, $ptr:expr) => {
        let i = find!(index, memmap[$ptr as usize].size);
        if memmap[$ptr as usize].prev != NULL_IDX {
            memmap[memmap[$ptr as usize].prev as usize].next = memmap[$ptr as usize].next;
        } else {
            freePageArr[i as usize] = if memmap[$ptr as usize].next != NULL_IDX { Some(memmap[$ptr as usize].next) } else { None };
        }
        if memmap[$ptr as usize].next != NULL_IDX {
            memmap[memmap[$ptr as usize].next as usize].prev = memmap[$ptr as usize].prev;
        }
    }


}



pub unsafe fn pmmDealloc(ptr: *mut usize, size_no_enum: usize) {
    let ptr_phys = ptr as usize;
    let index = find!(index, size_no_enum);
    let ptr_i = ptr_phys >> 12;
    if memmap[ptr_i].size == 0 {
        memmap[ptr_i].size = size_no_enum;
    }
    let kind = memmap[ptr_i].kind;
    memmap[ptr_i].is_free = true;
    memmap[ptr_i].flags = 0;



    if kind == 1 {
       let mut cb = (ptr_phys - size_no_enum) >> 12;
       while cb > 0 && memmap[cb].size == 0 {
           cb -= 1;
       }
       if memmap[cb].size > 0
           && cb + (memmap[cb].size >> 12) == ptr_i
           && memmap[cb].is_free
           && memmap[cb].kind == 1
       {
          if memmap[memmap[cb].leder as usize].useing == 0 && memmap[memmap[ptr_i].leder as usize].useing == 0 {
                if memmap[cb as usize].size == 0 {
                    memmap[cb as usize].size = size_no_enum;
                }
                pullOut!(cKchain,cb);
                merge!(ck,ptr_i,cb);
                return;
            } 
          }
            let leder = memmap[ptr_i].leder;
            let chunk_pages = find!(size, size_no_enum);
            let is_first = ptr_i == leder as usize;
            let at_frontier = ptr_i + chunk_pages >= leder as usize + (memmap[leder as usize].useing >> 12);
            let is_last = ptr_i + chunk_pages == leder as usize + (memmap[leder as usize].size >> 12);

            if !(is_first || at_frontier || is_last) {
                let parent_idx = find!(index, memmap[leder as usize].size);
                let new_idx = if index < parent_idx { index } else { parent_idx.saturating_sub(1).max(1) } as u32;

                memmap[ptr_i].next = cake[new_idx as usize].unwrap_or(NULL_IDX);
                if let Some(old) = cake[new_idx as usize] {
                    memmap[old as usize].prev = ptr_i as u32;
                }
                cake[new_idx as usize] = Some(ptr_i as u32);

                pullOut!(cKchain, leder);
                memmap[leder as usize].next = cake[new_idx as usize].unwrap_or(NULL_IDX);
                if let Some(old) = cake[new_idx as usize] {
                    memmap[old as usize].prev = leder;
                }
                cake[new_idx as usize] = Some(leder);
                let _fi_b = ((leder as usize) * FREE_INDEX_BUCKETS / MAX_PHYS_PAGES).min(FREE_INDEX_BUCKETS - 1);
                if freeIndexPoolBump < FREE_INDEX_POOL_LEN as u32 {
                    let _fi_n = freeIndexPoolBump;
                    freeIndexPoolBump += 1;
                    freeIndexNodePool[_fi_n as usize].index = leder;
                    freeIndexNodePool[_fi_n as usize].next = freeIndexArr[_fi_b];
                    freeIndexArr[_fi_b] = _fi_n;
                }
          } else {
                memmap[leder as usize].useing = memmap[leder as usize].useing.saturating_sub(size_no_enum);
                let _fi_b = ((leder as usize) * FREE_INDEX_BUCKETS / MAX_PHYS_PAGES).min(FREE_INDEX_BUCKETS - 1);
                if freeIndexPoolBump < FREE_INDEX_POOL_LEN as u32 {
                    let _fi_n = freeIndexPoolBump;
                    freeIndexPoolBump += 1;
                    freeIndexNodePool[_fi_n as usize].index = leder;
                    freeIndexNodePool[_fi_n as usize].next = freeIndexArr[_fi_b];
                    freeIndexArr[_fi_b] = _fi_n;
                }
          }
    }

    if kind == 0 {
        let mut block_i = ptr_i;
        let mut block_size = size_no_enum;

        if block_i > 0 {
            let mut left_i = block_i - 1;
            while left_i > 0 && memmap[left_i].size == 0 {
                left_i -= 1;
            }
            if memmap[left_i].size > 0
                && left_i + (memmap[left_i].size >> 12) == block_i
                && memmap[left_i].is_free
                && memmap[left_i].kind == 0
            {
                pullOut!(fBchain, left_i);
                block_size = memmap[left_i].size + size_no_enum;
                block_i = left_i;
                memmap[block_i] = memmapEntry::new(block_size, 0, true);
            }
        }

        let right_i = block_i + (block_size >> 12);
        if right_i < MAX_PHYS_PAGES && memmap[right_i].is_free && memmap[right_i].kind == 0 {
            pullOut!(fBchain, right_i);
            block_size += memmap[right_i].size;
            memmap[block_i] = memmapEntry::new(block_size, 0, true);
        }

        let mindex = find!(index, block_size);
        memmap[block_i].next = freePageArr[mindex as usize].unwrap_or(NULL_IDX);
        if let Some(old) = freePageArr[mindex as usize] {
            memmap[old as usize].prev = block_i as u32;
        }
        freePageArr[mindex as usize] = Some(block_i as u32);
        return;
    }


}


    


