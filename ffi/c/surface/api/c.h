/* api.h */
#ifndef API_H
#define API_H
#include "rust2/std.h"
#if STD_ABI != 2
#error "api.h needs rust2/std.h of std ABI 2"
#endif
#ifndef API_MUST_USE
#if (defined(__cplusplus) && __cplusplus >= 201703L) || (defined(_MSVC_LANG) && _MSVC_LANG >= 201703L) || \
    (defined(__STDC_VERSION__) && __STDC_VERSION__ >= 202311L)
#define API_MUST_USE [[nodiscard]]
#elif defined(__GNUC__)
#define API_MUST_USE __attribute__((warn_unused_result))
#else
#define API_MUST_USE
#endif
#endif
#ifdef __cplusplus
extern "C" {
#endif
#define API_CONTRACT ((uint64_t)0xc07ae5917c8ddaaaULL)
uint64_t api_contract(void);
#ifndef API_H_TYPES
#define API_H_TYPES
uint32_t api_target(void);
#define API_STD_ABI ((uint32_t)2)
uint32_t api_std_abi(void);
const char *api_status_message(std_status status);
const char *api_status_holder(void);
void api_buf_free(std_buf buf);
API_MUST_USE std_buf api_buf_copy(std_buf view);
API_MUST_USE std_buf api_buf_clone(std_buf buf);
API_MUST_USE std_buf api_ref_bytes(std_bytes_ref borrowed, std_status *status);
API_MUST_USE std_bytes_ref api_buf_as_ref(std_buf buf);
API_MUST_USE std_str_ref api_str_as_ref(std_buf buf);
void api_thread_wake(std_waker wake);
void api_thread_drain(void);
typedef struct api_payload {
	void *data;
	void (*free)(void *data);
	const void *tag;
} api_payload;
typedef struct api_payload_future {
	bool (*poll)(void *data, std_waker waker, api_payload *out);
	void (*free)(void *data);
	void *data;
} api_payload_future;
API_MUST_USE api_payload_future api_payload_future_from(std_foreign_future future);
typedef struct api_Board api_Board;
typedef struct api_Board_ref { std_ref raw; } api_Board_ref;
typedef struct api_Board_mut { api_Board_ref shared; } api_Board_mut;
typedef struct api_Tab api_Tab;
typedef struct api_Receipt api_Receipt;
typedef struct api_Draft api_Draft;
typedef struct api_Filed_Receipt api_Filed_Receipt;
typedef struct api_Pad_u16 api_Pad_u16;
typedef struct api_Pad_u16_ref { std_ref raw; } api_Pad_u16_ref;
typedef struct api_Pad_u16_mut { api_Pad_u16_ref shared; } api_Pad_u16_mut;
typedef struct api_Pad_u8 api_Pad_u8;
typedef struct api_Pad_u8_ref { std_ref raw; } api_Pad_u8_ref;
typedef struct api_Pad_u8_mut { api_Pad_u8_ref shared; } api_Pad_u8_mut;
typedef struct api_Layered api_Layered;
typedef struct api_Layered_ref { std_ref raw; } api_Layered_ref;
typedef struct api_Layered_mut { api_Layered_ref shared; } api_Layered_mut;
typedef struct api_Marker api_Marker;
typedef struct api_Marker_ref { std_ref raw; } api_Marker_ref;
typedef struct api_Marker_mut { api_Marker_ref shared; } api_Marker_mut;
typedef struct api_Batch api_Batch;
typedef struct api_Batch_ref { std_ref raw; } api_Batch_ref;
typedef struct api_Batch_mut { api_Batch_ref shared; } api_Batch_mut;
typedef struct api_Batch_2 api_Batch_2;
typedef struct api_Batch_2_ref { std_ref raw; } api_Batch_2_ref;
typedef struct api_Batch_2_mut { api_Batch_2_ref shared; } api_Batch_2_mut;
typedef struct api_Waiter api_Waiter;
typedef struct api_Waiter_ref { std_ref raw; } api_Waiter_ref;
typedef struct api_Waiter_mut { api_Waiter_ref shared; } api_Waiter_mut;
typedef struct api_Feed api_Feed;
typedef struct api_Feed_ref { std_ref raw; } api_Feed_ref;
typedef struct api_Feed_mut { api_Feed_ref shared; } api_Feed_mut;
typedef struct api_Countdown api_Countdown;
typedef struct api_Countdown_ref { std_ref raw; } api_Countdown_ref;
typedef struct api_Countdown_mut { api_Countdown_ref shared; } api_Countdown_mut;
typedef struct api_Retired api_Retired;
typedef struct api_Retired_ref { std_ref raw; } api_Retired_ref;
typedef struct api_Retired_mut { api_Retired_ref shared; } api_Retired_mut;
typedef struct api_Folio api_Folio;
typedef struct api_Folio_ref { std_ref raw; } api_Folio_ref;
typedef struct api_Folio_mut { api_Folio_ref shared; } api_Folio_mut;
typedef struct api_Moor api_Moor;
typedef struct api_Moor_ref { std_ref raw; } api_Moor_ref;
typedef struct api_Moor_mut { api_Moor_ref shared; } api_Moor_mut;
typedef struct api_Logger api_Logger;
typedef struct api_Logger_ref { std_ref raw; } api_Logger_ref;
typedef struct api_Logger_mut { api_Logger_ref shared; } api_Logger_mut;
typedef struct api_Journal api_Journal;
typedef struct api_Journal_ref { std_ref raw; } api_Journal_ref;
typedef struct api_Journal_mut { api_Journal_ref shared; } api_Journal_mut;
typedef struct api_Epilogue api_Epilogue;
typedef struct api_Epilogue_ref { std_ref raw; } api_Epilogue_ref;
typedef struct api_Epilogue_mut { api_Epilogue_ref shared; } api_Epilogue_mut;
typedef struct api_Wrapped api_Wrapped;
typedef struct api_Wrapped_ref { std_ref raw; } api_Wrapped_ref;
typedef struct api_Wrapped_mut { api_Wrapped_ref shared; } api_Wrapped_mut;
typedef struct api_Relabeled api_Relabeled;
typedef struct api_Relabeled_ref { std_ref raw; } api_Relabeled_ref;
typedef struct api_Relabeled_mut { api_Relabeled_ref shared; } api_Relabeled_mut;
typedef struct api_Buffer api_Buffer;
typedef struct api_Buffer_ref { std_ref raw; } api_Buffer_ref;
typedef struct api_Buffer_mut { api_Buffer_ref shared; } api_Buffer_mut;
typedef struct api_LocalWaiter api_LocalWaiter;
typedef struct api_LocalWaiter_ref { std_ref raw; } api_LocalWaiter_ref;
typedef struct api_LocalWaiter_mut { api_LocalWaiter_ref shared; } api_LocalWaiter_mut;
typedef struct api_Retry api_Retry;
typedef struct api_Retry_ref { std_ref raw; } api_Retry_ref;
typedef struct api_Retry_mut { api_Retry_ref shared; } api_Retry_mut;
typedef struct api_Digest api_Digest;
typedef struct api_Digest_ref { std_ref raw; } api_Digest_ref;
typedef struct api_Digest_mut { api_Digest_ref shared; } api_Digest_mut;
typedef struct api_Cursor api_Cursor;
typedef struct api_Cursor_ref { std_ref raw; } api_Cursor_ref;
typedef struct api_Cursor_mut { api_Cursor_ref shared; } api_Cursor_mut;
typedef struct api_Outer_Inner_u8 api_Outer_Inner_u8;
typedef struct api_Outer_Inner_u8_ref { std_ref raw; } api_Outer_Inner_u8_ref;
typedef struct api_Outer_Inner_u8_mut { api_Outer_Inner_u8_ref shared; } api_Outer_Inner_u8_mut;
typedef struct api_Slot_u32 api_Slot_u32;
typedef struct api_Slot_u32_ref { std_ref raw; } api_Slot_u32_ref;
typedef struct api_Slot_u32_mut { api_Slot_u32_ref shared; } api_Slot_u32_mut;
typedef struct api_Slot_u8 api_Slot_u8;
typedef struct api_Slot_u8_ref { std_ref raw; } api_Slot_u8_ref;
typedef struct api_Slot_u8_mut { api_Slot_u8_ref shared; } api_Slot_u8_mut;
typedef struct api_Resolving api_Resolving;
typedef struct api_Resolving_ref { std_ref raw; } api_Resolving_ref;
typedef struct api_Resolving_mut { api_Resolving_ref shared; } api_Resolving_mut;
typedef struct api_Codecs api_Codecs;
typedef struct api_Codecs_ref { std_ref raw; } api_Codecs_ref;
typedef struct api_Codecs_mut { api_Codecs_ref shared; } api_Codecs_mut;
typedef struct api_Der api_Der;
typedef struct api_Der_ref { std_ref raw; } api_Der_ref;
typedef struct api_Der_mut { api_Der_ref shared; } api_Der_mut;
typedef struct api_Verbosity api_Verbosity;
typedef struct api_Verbosity_ref { std_ref raw; } api_Verbosity_ref;
typedef struct api_Verbosity_mut { api_Verbosity_ref shared; } api_Verbosity_mut;
typedef struct api_Site api_Site;
typedef struct api_Site_ref { std_ref raw; } api_Site_ref;
typedef struct api_Site_mut { api_Site_ref shared; } api_Site_mut;
typedef struct api_Trail api_Trail;
typedef struct api_Trail_ref { std_ref raw; } api_Trail_ref;
typedef struct api_Trail_mut { api_Trail_ref shared; } api_Trail_mut;
typedef struct api_Worker api_Worker;
typedef struct api_Worker_ref { std_ref raw; } api_Worker_ref;
typedef struct api_Worker_mut { api_Worker_ref shared; } api_Worker_mut;
typedef struct api_Handle api_Handle;
typedef struct api_Handle_ref { std_ref raw; } api_Handle_ref;
typedef struct api_Handle_mut { api_Handle_ref shared; } api_Handle_mut;
typedef struct api_Holder api_Holder;
typedef struct api_Holder_ref { std_ref raw; } api_Holder_ref;
typedef struct api_Holder_mut { api_Holder_ref shared; } api_Holder_mut;
typedef struct api_Tag api_Tag;
typedef struct api_Tag_ref { std_ref raw; } api_Tag_ref;
typedef struct api_Tag_mut { api_Tag_ref shared; } api_Tag_mut;
typedef struct api_Shelf api_Shelf;
typedef struct api_Shelf_ref { std_ref raw; } api_Shelf_ref;
typedef struct api_Shelf_mut { api_Shelf_ref shared; } api_Shelf_mut;
typedef struct api_Scratch api_Scratch;
typedef struct api_Scratch_ref { std_ref raw; } api_Scratch_ref;
typedef struct api_Scratch_mut { api_Scratch_ref shared; } api_Scratch_mut;
typedef struct api_Leaf api_Leaf;
typedef struct api_Leaf_ref { std_ref raw; } api_Leaf_ref;
typedef struct api_Leaf_mut { api_Leaf_ref shared; } api_Leaf_mut;
typedef struct api_Satchel api_Satchel;
typedef struct api_Satchel_ref { std_ref raw; } api_Satchel_ref;
typedef struct api_Satchel_mut { api_Satchel_ref shared; } api_Satchel_mut;
typedef struct api_KeyIndex api_KeyIndex;
typedef struct api_KeyIndex_ref { std_ref raw; } api_KeyIndex_ref;
typedef struct api_KeyIndex_mut { api_KeyIndex_ref shared; } api_KeyIndex_mut;
typedef struct api_Lexicon api_Lexicon;
typedef struct api_Lexicon_ref { std_ref raw; } api_Lexicon_ref;
typedef struct api_Lexicon_mut { api_Lexicon_ref shared; } api_Lexicon_mut;
typedef struct api_Area api_Area;
typedef struct api_Area_ref { std_ref raw; } api_Area_ref;
typedef struct api_Area_mut { api_Area_ref shared; } api_Area_mut;
typedef struct api_Counter api_Counter;
typedef struct api_Counter_ref { std_ref raw; } api_Counter_ref;
typedef struct api_Counter_mut { api_Counter_ref shared; } api_Counter_mut;
typedef struct api_Meter api_Meter;
typedef struct api_Meter_ref { std_ref raw; } api_Meter_ref;
typedef struct api_Meter_mut { api_Meter_ref shared; } api_Meter_mut;
typedef struct api_Meters api_Meters;
typedef struct api_Meters_ref { std_ref raw; } api_Meters_ref;
typedef struct api_Meters_mut { api_Meters_ref shared; } api_Meters_mut;
typedef struct api_Registry api_Registry;
typedef struct api_Registry_ref { std_ref raw; } api_Registry_ref;
typedef struct api_Registry_mut { api_Registry_ref shared; } api_Registry_mut;
typedef struct api_Ledger api_Ledger;
typedef struct api_Ledger_ref { std_ref raw; } api_Ledger_ref;
typedef struct api_Ledger_mut { api_Ledger_ref shared; } api_Ledger_mut;
typedef struct api_Slip api_Slip;
typedef struct api_Sheet api_Sheet;
typedef struct api_Sheet_ref { std_ref raw; } api_Sheet_ref;
typedef struct api_Sheet_mut { api_Sheet_ref shared; } api_Sheet_mut;
typedef struct api_Name api_Name;
typedef struct api_Name_ref { std_ref raw; } api_Name_ref;
typedef struct api_Name_mut { api_Name_ref shared; } api_Name_mut;
typedef struct api_Channel api_Channel;
typedef struct api_Channel_ref { std_ref raw; } api_Channel_ref;
typedef struct api_Channel_mut { api_Channel_ref shared; } api_Channel_mut;
typedef struct api_Gap api_Gap;
typedef struct api_Berth api_Berth;
typedef struct api_Mark api_Mark;
typedef struct api_Hasp api_Hasp;
typedef struct api_Hasp_ref { std_ref raw; } api_Hasp_ref;
typedef struct api_Hasp_mut { api_Hasp_ref shared; } api_Hasp_mut;
typedef struct api_Message api_Message;
typedef struct api_Message_ref { std_ref raw; } api_Message_ref;
typedef struct api_Message_mut { api_Message_ref shared; } api_Message_mut;
typedef struct api_Node api_Node;
typedef struct api_Node_ref { std_ref raw; } api_Node_ref;
typedef struct api_Node_mut { api_Node_ref shared; } api_Node_mut;
typedef struct api_Tally api_Tally;
typedef struct api_Tally_ref { std_ref raw; } api_Tally_ref;
typedef struct api_Tally_mut { api_Tally_ref shared; } api_Tally_mut;
typedef struct api_Tallies api_Tallies;
typedef struct api_Tallies_ref { std_ref raw; } api_Tallies_ref;
typedef struct api_Tallies_mut { api_Tallies_ref shared; } api_Tallies_mut;
typedef struct api_Local api_Local;
typedef struct api_Local_ref { std_ref raw; } api_Local_ref;
typedef struct api_Local_mut { api_Local_ref shared; } api_Local_mut;
typedef struct api_Badge api_Badge;
typedef struct api_Fudged api_Fudged;
typedef struct api_Fudged_ref { std_ref raw; } api_Fudged_ref;
typedef struct api_Fudged_mut { api_Fudged_ref shared; } api_Fudged_mut;
typedef struct api_Plain api_Plain;
typedef struct api_Plain_ref { std_ref raw; } api_Plain_ref;
typedef struct api_Plain_mut { api_Plain_ref shared; } api_Plain_mut;
typedef struct api_PlainState api_PlainState;
typedef struct api_PlainState_ref { std_ref raw; } api_PlainState_ref;
typedef struct api_PlainState_mut { api_PlainState_ref shared; } api_PlainState_mut;
typedef struct api_Labeled api_Labeled;
typedef struct api_Labeled_ref { std_ref raw; } api_Labeled_ref;
typedef struct api_Labeled_mut { api_Labeled_ref shared; } api_Labeled_mut;
typedef struct api_Gauge api_Gauge;
typedef struct api_Gauge_ref { std_ref raw; } api_Gauge_ref;
typedef struct api_Gauge_mut { api_Gauge_ref shared; } api_Gauge_mut;
typedef struct api_Latch api_Latch;
typedef struct api_Latch_ref { std_ref raw; } api_Latch_ref;
typedef struct api_Latch_mut { api_Latch_ref shared; } api_Latch_mut;
typedef struct api_Token api_Token;
typedef struct api_Token_ref { std_ref raw; } api_Token_ref;
typedef struct api_Token_mut { api_Token_ref shared; } api_Token_mut;
typedef struct api_Stack api_Stack;
typedef struct api_Stack_ref { std_ref raw; } api_Stack_ref;
typedef struct api_Stack_mut { api_Stack_ref shared; } api_Stack_mut;
typedef struct api_Refusal api_Refusal;
typedef struct api_Refusal_ref { std_ref raw; } api_Refusal_ref;
typedef struct api_Refusal_mut { api_Refusal_ref shared; } api_Refusal_mut;
typedef struct api_Fault api_Fault;
typedef struct api_Fault_ref { std_ref raw; } api_Fault_ref;
typedef struct api_Fault_mut { api_Fault_ref shared; } api_Fault_mut;
typedef struct api_c api_c;
typedef struct api_c_ref { std_ref raw; } api_c_ref;
typedef struct api_c_mut { api_c_ref shared; } api_c_mut;
typedef struct api_Quantity api_Quantity;
typedef struct api_Quantity_ref { std_ref raw; } api_Quantity_ref;
typedef struct api_Quantity_mut { api_Quantity_ref shared; } api_Quantity_mut;
typedef struct api_Pass api_Pass;
typedef struct api_Pass_ref { std_ref raw; } api_Pass_ref;
typedef struct api_Pass_mut { api_Pass_ref shared; } api_Pass_mut;
typedef struct api_Key api_Key;
typedef struct api_Key_ref { std_ref raw; } api_Key_ref;
typedef struct api_Key_mut { api_Key_ref shared; } api_Key_mut;
typedef struct api_Pinboard api_Pinboard;
typedef struct api_Pinboard_ref { std_ref raw; } api_Pinboard_ref;
typedef struct api_Pinboard_mut { api_Pinboard_ref shared; } api_Pinboard_mut;
typedef struct api_Book api_Book;
typedef struct api_Book_ref { std_ref raw; } api_Book_ref;
typedef struct api_Book_mut { api_Book_ref shared; } api_Book_mut;
typedef struct api_UniqueKey api_UniqueKey;
typedef struct api_UniqueKey_ref { std_ref raw; } api_UniqueKey_ref;
typedef struct api_UniqueKey_mut { api_UniqueKey_ref shared; } api_UniqueKey_mut;
typedef struct api_CopyKey api_CopyKey;
typedef struct api_KeyBag api_KeyBag;
typedef struct api_KeyBag_ref { std_ref raw; } api_KeyBag_ref;
typedef struct api_KeyBag_mut { api_KeyBag_ref shared; } api_KeyBag_mut;
typedef struct api_clash_Seed api_clash_Seed;
typedef struct api_clash_Seed_ref { std_ref raw; } api_clash_Seed_ref;
typedef struct api_clash_Seed_mut { api_clash_Seed_ref shared; } api_clash_Seed_mut;
typedef struct api_clash_Empty_string api_clash_Empty_string;
typedef struct api_clash_Empty_string_ref { std_ref raw; } api_clash_Empty_string_ref;
typedef struct api_clash_Empty_string_mut { api_clash_Empty_string_ref shared; } api_clash_Empty_string_mut;
typedef struct api_clash_Store api_clash_Store;
typedef struct api_clash_Store_ref { std_ref raw; } api_clash_Store_ref;
typedef struct api_clash_Store_mut { api_clash_Store_ref shared; } api_clash_Store_mut;
typedef struct api_clash_Reader api_clash_Reader;
typedef struct api_clash_Reader_ref { std_ref raw; } api_clash_Reader_ref;
typedef struct api_clash_Reader_mut { api_clash_Reader_ref shared; } api_clash_Reader_mut;
typedef struct api_clash_Notch_ api_clash_Notch_;
typedef struct api_clash_Notch_ref { std_ref raw; } api_clash_Notch_ref;
typedef struct api_clash_Notch_mut { api_clash_Notch_ref shared; } api_clash_Notch_mut;
typedef struct api_tls_Session api_tls_Session;
typedef struct api_tls_Session_ref { std_ref raw; } api_tls_Session_ref;
typedef struct api_tls_Session_mut { api_tls_Session_ref shared; } api_tls_Session_mut;
typedef struct api_Url api_Url;
typedef struct api_Url_ref { std_ref raw; } api_Url_ref;
typedef struct api_Url_mut { api_Url_ref shared; } api_Url_mut;
typedef struct api_Json api_Json;
typedef struct api_Json_ref { std_ref raw; } api_Json_ref;
typedef struct api_Json_mut { api_Json_ref shared; } api_Json_mut;
typedef struct api_Instant api_Instant;
typedef struct api_IoError api_IoError;
typedef struct api_IoError_ref { std_ref raw; } api_IoError_ref;
typedef struct api_IoError_mut { api_IoError_ref shared; } api_IoError_mut;
typedef struct api_std_num_ParseIntError api_std_num_ParseIntError;
typedef struct api_tls_Config api_tls_Config;
typedef struct api_tls_Cert api_tls_Cert;
typedef struct api_tls_Resolver api_tls_Resolver;
typedef struct api_tls_Codec api_tls_Codec;
typedef struct api_Spawned api_Spawned;
typedef struct api_Spawned_ref { std_ref raw; } api_Spawned_ref;
typedef struct api_Spawned_mut { api_Spawned_ref shared; } api_Spawned_mut;
typedef struct api_LogThread api_LogThread;
typedef struct api_LogThread_ref { std_ref raw; } api_LogThread_ref;
typedef struct api_LogThread_mut { api_LogThread_ref shared; } api_LogThread_mut;
typedef struct api_LogKeeper api_LogKeeper;
typedef struct api_LogKeeper_ref { std_ref raw; } api_LogKeeper_ref;
typedef struct api_LogKeeper_mut { api_LogKeeper_ref shared; } api_LogKeeper_mut;
typedef struct api_Pinned api_Pinned;
typedef struct api_Pinned_ref { std_ref raw; } api_Pinned_ref;
typedef struct api_Pinned_mut { api_Pinned_ref shared; } api_Pinned_mut;
typedef struct api_Guarded api_Guarded;
typedef struct api_Guarded_ref { std_ref raw; } api_Guarded_ref;
typedef struct api_Guarded_mut { api_Guarded_ref shared; } api_Guarded_mut;
typedef struct api_Barrier api_Barrier;
typedef struct api_Barrier_ref { std_ref raw; } api_Barrier_ref;
typedef struct api_Barrier_mut { api_Barrier_ref shared; } api_Barrier_mut;
typedef struct api_Hooked api_Hooked;
typedef struct api_Hooked_ref { std_ref raw; } api_Hooked_ref;
typedef struct api_Hooked_mut { api_Hooked_ref shared; } api_Hooked_mut;
typedef struct api_Forged api_Forged;
typedef struct api_Forged_ref { std_ref raw; } api_Forged_ref;
typedef struct api_Forged_mut { api_Forged_ref shared; } api_Forged_mut;
typedef struct api_Part api_Part;
typedef struct api_Part_ref { std_ref raw; } api_Part_ref;
typedef struct api_Part_mut { api_Part_ref shared; } api_Part_mut;
typedef struct api_Tolled api_Tolled;
typedef struct api_Tolled_ref { std_ref raw; } api_Tolled_ref;
typedef struct api_Tolled_mut { api_Tolled_ref shared; } api_Tolled_mut;
typedef enum api_Shape {
	API_SHAPE_CIRCLE = 1,
	API_SHAPE_SQUARE = 4,
} api_Shape;
typedef enum api_Status_2 {
	API_STATUS_2_MOVED = 0,
	API_STATUS_2_KEPT = 1,
} api_Status_2;
typedef enum api_Family {
	API_FAMILY_NATIVE = 0,
	API_FAMILY_WASM = 1,
} api_Family;
typedef enum api_VecClashTone {
	API_VECCLASHTONE_ERROR = 0,
} api_VecClashTone;
typedef enum api_Tier {
	API_TIER_LOW = 0,
	API_TIER_HIGH = 1,
	API_TIER_COMPARE_TO = 2,
	API_TIER_PARTIAL_COMPARE_TO = 3,
} api_Tier;
typedef enum api_TagAlias {
	API_TAGALIAS_FIRST = 7,
	API_TAGALIAS_SECOND = 1,
} api_TagAlias;
typedef enum api_clash_Level {
	API_CLASH_LEVEL_DEFAULT = 0,
	API_CLASH_LEVEL_DEBUG = 1,
} api_clash_Level;
typedef enum api_clash_Op {
	API_CLASH_OP_DELETE_ = 0,
	API_CLASH_OP_DELETE = 1,
} api_clash_Op;
typedef enum api_Level {
	API_LEVEL_ERROR = 0,
	API_LEVEL_WARN = 1,
	API_LEVEL_INFO = 2,
	API_LEVEL_DEBUG = 3,
	API_LEVEL_TRACE = 4,
} api_Level;
typedef struct api_Badged {
	api_Badge *badge;
} api_Badged;
typedef struct api_vec_Badged {
	const api_Badged *ptr;
	size_t len;
	void *owner;
} api_vec_Badged;
void api_vec_Badged_free(api_vec_Badged vec);
typedef struct api_vec_bytes {
	const std_buf *ptr;
	size_t len;
	void *owner;
} api_vec_bytes;
void api_vec_bytes_free(api_vec_bytes vec);
typedef enum api_ByteItem_tag {
	API_BYTEITEM_EMPTY = 0,
	API_BYTEITEM_DATA = 1,
} api_ByteItem_tag;
typedef struct api_ByteItem_Data {
	std_buf _0;
} api_ByteItem_Data;
typedef struct api_ByteItem {
	api_ByteItem_tag tag;
	union {
		api_ByteItem_Data data_;
	};
} api_ByteItem;
typedef struct api_ByteFields {
	std_buf payload;
	std_buf extra;
	api_vec_bytes parts;
	api_ByteItem item;
} api_ByteFields;
typedef struct api_vec_ByteFields {
	const api_ByteFields *ptr;
	size_t len;
	void *owner;
} api_vec_ByteFields;
void api_vec_ByteFields_free(api_vec_ByteFields vec);
typedef struct api_Cell {
	uint32_t row;
	uint32_t col;
} api_Cell;
typedef struct api_vec_Cell {
	const api_Cell *ptr;
	size_t len;
	void *owner;
} api_vec_Cell;
void api_vec_Cell_free(api_vec_Cell vec);
typedef struct api_vec_Counter {
	api_Counter *const *ptr;
	size_t len;
	void *owner;
} api_vec_Counter;
void api_vec_Counter_free(api_vec_Counter vec);
typedef struct api_vec_Fudged {
	api_Fudged *const *ptr;
	size_t len;
	void *owner;
} api_vec_Fudged;
void api_vec_Fudged_free(api_vec_Fudged vec);
typedef struct api_IdKey {
	uint32_t id;
	double ignored;
	std_buf kotlin;
	api_CopyKey *handle;
} api_IdKey;
typedef struct api_vec_IdKey {
	const api_IdKey *ptr;
	size_t len;
	void *owner;
} api_vec_IdKey;
void api_vec_IdKey_free(api_vec_IdKey vec);
typedef struct api_vec_Key {
	api_Key *const *ptr;
	size_t len;
	void *owner;
} api_vec_Key;
void api_vec_Key_free(api_vec_Key vec);
typedef struct api_vec_KeyBag {
	api_KeyBag *const *ptr;
	size_t len;
	void *owner;
} api_vec_KeyBag;
void api_vec_KeyBag_free(api_vec_KeyBag vec);
typedef struct api_vec_path {
	const std_buf *ptr;
	size_t len;
	void *owner;
} api_vec_path;
void api_vec_path_free(api_vec_path vec);
typedef struct api_tuple_path_u32 {
	std_buf _0;
	uint32_t _1;
} api_tuple_path_u32;
typedef struct api_vec_tuple_path_u32 {
	const api_tuple_path_u32 *ptr;
	size_t len;
	void *owner;
} api_vec_tuple_path_u32;
void api_vec_tuple_path_u32_free(api_vec_tuple_path_u32 vec);
typedef struct api_vec_u32 {
	const uint32_t *ptr;
	size_t len;
	void *owner;
} api_vec_u32;
void api_vec_u32_free(api_vec_u32 vec);
typedef struct api_Tagged {
	uint32_t id;
	std_buf label;
} api_Tagged;
typedef struct api_vec_Tagged {
	const api_Tagged *ptr;
	size_t len;
	void *owner;
} api_vec_Tagged;
void api_vec_Tagged_free(api_vec_Tagged vec);
typedef struct api_KeyFields {
	api_vec_path paths;
	api_vec_tuple_path_u32 names;
	api_vec_u32 point;
	api_vec_Tagged tags;
	std_socket_addr address;
	std_buf bytes;
	std_duration elapsed;
} api_KeyFields;
typedef struct api_vec_KeyFields {
	const api_KeyFields *ptr;
	size_t len;
	void *owner;
} api_vec_KeyFields;
void api_vec_KeyFields_free(api_vec_KeyFields vec);
typedef struct api_KeyRef {
	api_CopyKey *key;
} api_KeyRef;
typedef struct api_vec_KeyRef {
	const api_KeyRef *ptr;
	size_t len;
	void *owner;
} api_vec_KeyRef;
void api_vec_KeyRef_free(api_vec_KeyRef vec);
typedef struct api_Point {
	int32_t x;
	int32_t y;
} api_Point;
typedef struct api_option_Point {
	bool some;
	api_Point value;
} api_option_Point;
typedef struct api_option_duration {
	bool some;
	std_duration value;
} api_option_duration;
typedef struct api_Label {
	std_buf name;
	api_option_Point at;
	api_option_duration ttl;
} api_Label;
typedef struct api_vec_Label {
	const api_Label *ptr;
	size_t len;
	void *owner;
} api_vec_Label;
void api_vec_Label_free(api_vec_Label vec);
typedef struct api_PathEntry {
	std_buf path;
	uint32_t count;
} api_PathEntry;
typedef struct api_vec_PathEntry {
	const api_PathEntry *ptr;
	size_t len;
	void *owner;
} api_vec_PathEntry;
void api_vec_PathEntry_free(api_vec_PathEntry vec);
typedef struct api_vec_Point {
	const api_Point *ptr;
	size_t len;
	void *owner;
} api_vec_Point;
void api_vec_Point_free(api_vec_Point vec);
typedef struct api_vec_Refusal {
	api_Refusal *const *ptr;
	size_t len;
	void *owner;
} api_vec_Refusal;
void api_vec_Refusal_free(api_vec_Refusal vec);
typedef struct api_Rung {
	uint64_t n;
} api_Rung;
typedef struct api_vec_Rung {
	const api_Rung *ptr;
	size_t len;
	void *owner;
} api_vec_Rung;
void api_vec_Rung_free(api_vec_Rung vec);
typedef struct api_Seat {
	api_Mark *mark;
	uint32_t row;
} api_Seat;
typedef struct api_vec_Seat {
	const api_Seat *ptr;
	size_t len;
	void *owner;
} api_vec_Seat;
void api_vec_Seat_free(api_vec_Seat vec);
typedef struct api_vec_Shape {
	const api_Shape *ptr;
	size_t len;
	void *owner;
} api_vec_Shape;
void api_vec_Shape_free(api_vec_Shape vec);
typedef struct api_vec_TagAlias {
	const api_TagAlias *ptr;
	size_t len;
	void *owner;
} api_vec_TagAlias;
void api_vec_TagAlias_free(api_vec_TagAlias vec);
typedef enum api_TagChoice_tag {
	API_TAGCHOICE_LEFT = 0,
	API_TAGCHOICE_RIGHT = 1,
} api_TagChoice_tag;
typedef struct api_TagChoice_Left {
	uint32_t _0;
} api_TagChoice_Left;
typedef struct api_TagChoice_Right {
	uint32_t _0;
} api_TagChoice_Right;
typedef struct api_TagChoice {
	api_TagChoice_tag tag;
	union {
		api_TagChoice_Left left;
		api_TagChoice_Right right;
	};
} api_TagChoice;
typedef struct api_vec_TagChoice {
	const api_TagChoice *ptr;
	size_t len;
	void *owner;
} api_vec_TagChoice;
void api_vec_TagChoice_free(api_vec_TagChoice vec);
typedef struct api_TaggedOuter {
	api_Tagged tag;
	uint32_t count;
} api_TaggedOuter;
typedef struct api_vec_TaggedOuter {
	const api_TaggedOuter *ptr;
	size_t len;
	void *owner;
} api_vec_TaggedOuter;
void api_vec_TaggedOuter_free(api_vec_TaggedOuter vec);
typedef struct api_Ticket {
	uint32_t opaque[1];
} api_Ticket;
typedef struct api_vec_Ticket {
	const api_Ticket *ptr;
	size_t len;
	void *owner;
} api_vec_Ticket;
void api_vec_Ticket_free(api_vec_Ticket vec);
typedef struct api_vec_Token {
	api_Token *const *ptr;
	size_t len;
	void *owner;
} api_vec_Token;
void api_vec_Token_free(api_vec_Token vec);
typedef struct api_vec_Tolled {
	api_Tolled *const *ptr;
	size_t len;
	void *owner;
} api_vec_Tolled;
void api_vec_Tolled_free(api_vec_Tolled vec);
typedef struct api_vec_UniqueKey {
	api_UniqueKey *const *ptr;
	size_t len;
	void *owner;
} api_vec_UniqueKey;
void api_vec_UniqueKey_free(api_vec_UniqueKey vec);
typedef struct api_array_u8_4 {
	uint8_t items[4];
} api_array_u8_4;
typedef struct api_vec_array_u8_4 {
	const api_array_u8_4 *ptr;
	size_t len;
	void *owner;
} api_vec_array_u8_4;
void api_vec_array_u8_4_free(api_vec_array_u8_4 vec);
typedef struct api_bound_u64 {
	std_bound kind;
	uint64_t value;
} api_bound_u64;
typedef struct api_vec_bound_u64 {
	const api_bound_u64 *ptr;
	size_t len;
	void *owner;
} api_vec_bound_u64;
void api_vec_bound_u64_free(api_vec_bound_u64 vec);
typedef struct api_bounds_u64 {
	api_bound_u64 start;
	api_bound_u64 end;
} api_bounds_u64;
typedef struct api_vec_bounds_u64 {
	const api_bounds_u64 *ptr;
	size_t len;
	void *owner;
} api_vec_bounds_u64;
void api_vec_bounds_u64_free(api_vec_bounds_u64 vec);
typedef struct api_vec_clash_Notch_ {
	api_clash_Notch_ *const *ptr;
	size_t len;
	void *owner;
} api_vec_clash_Notch_;
void api_vec_clash_Notch_free(api_vec_clash_Notch_ vec);
typedef struct api_clash_Tone {
	uint16_t hz;
} api_clash_Tone;
typedef struct api_vec_clash_Tone {
	const api_clash_Tone *ptr;
	size_t len;
	void *owner;
} api_vec_clash_Tone;
void api_vec_clash_Tone_free(api_vec_clash_Tone vec);
typedef struct api_vec_f32 {
	const float *ptr;
	size_t len;
	void *owner;
} api_vec_f32;
void api_vec_f32_free(api_vec_f32 vec);
typedef struct api_vec_f64 {
	const double *ptr;
	size_t len;
	void *owner;
} api_vec_f64;
void api_vec_f64_free(api_vec_f64 vec);
typedef struct api_vec_i16 {
	const int16_t *ptr;
	size_t len;
	void *owner;
} api_vec_i16;
void api_vec_i16_free(api_vec_i16 vec);
typedef struct api_vec_i32 {
	const int32_t *ptr;
	size_t len;
	void *owner;
} api_vec_i32;
void api_vec_i32_free(api_vec_i32 vec);
typedef struct api_vec_i64 {
	const int64_t *ptr;
	size_t len;
	void *owner;
} api_vec_i64;
void api_vec_i64_free(api_vec_i64 vec);
typedef struct api_vec_i8 {
	const int8_t *ptr;
	size_t len;
	void *owner;
} api_vec_i8;
void api_vec_i8_free(api_vec_i8 vec);
typedef struct api_vec_ip_addr {
	const std_ip_addr *ptr;
	size_t len;
	void *owner;
} api_vec_ip_addr;
void api_vec_ip_addr_free(api_vec_ip_addr vec);
typedef struct api_vec_option_path {
	const std_buf *ptr;
	size_t len;
	void *owner;
} api_vec_option_path;
void api_vec_option_path_free(api_vec_option_path vec);
typedef struct api_vec_option_vec_u32 {
	const api_vec_u32 *ptr;
	size_t len;
	void *owner;
} api_vec_option_vec_u32;
void api_vec_option_vec_u32_free(api_vec_option_vec_u32 vec);
typedef struct api_range_u32 {
	uint32_t start;
	uint32_t end;
} api_range_u32;
typedef struct api_vec_range_u32 {
	const api_range_u32 *ptr;
	size_t len;
	void *owner;
} api_vec_range_u32;
void api_vec_range_u32_free(api_vec_range_u32 vec);
typedef struct api_result_u32_string {
	bool ok;
	uint32_t value;
	std_buf error;
} api_result_u32_string;
typedef struct api_vec_result_u32_string {
	const api_result_u32_string *ptr;
	size_t len;
	void *owner;
} api_vec_result_u32_string;
void api_vec_result_u32_string_free(api_vec_result_u32_string vec);
typedef struct api_vec_socket_addr {
	const std_socket_addr *ptr;
	size_t len;
	void *owner;
} api_vec_socket_addr;
void api_vec_socket_addr_free(api_vec_socket_addr vec);
typedef struct api_vec_socket_addr_v4 {
	const std_socket_addr_v4 *ptr;
	size_t len;
	void *owner;
} api_vec_socket_addr_v4;
void api_vec_socket_addr_v4_free(api_vec_socket_addr_v4 vec);
typedef struct api_vec_socket_addr_v6 {
	const std_socket_addr_v6 *ptr;
	size_t len;
	void *owner;
} api_vec_socket_addr_v6;
void api_vec_socket_addr_v6_free(api_vec_socket_addr_v6 vec);
typedef struct api_vec_string {
	const std_buf *ptr;
	size_t len;
	void *owner;
} api_vec_string;
void api_vec_string_free(api_vec_string vec);
typedef struct api_vec_tls_Cert {
	api_tls_Cert *const *ptr;
	size_t len;
	void *owner;
} api_vec_tls_Cert;
void api_vec_tls_Cert_free(api_vec_tls_Cert vec);
typedef struct api_vec_tls_Codec {
	api_tls_Codec *const *ptr;
	size_t len;
	void *owner;
} api_vec_tls_Codec;
void api_vec_tls_Codec_free(api_vec_tls_Codec vec);
typedef struct api_tuple_Cell_f64 {
	api_Cell _0;
	double _1;
} api_tuple_Cell_f64;
typedef struct api_vec_tuple_Cell_f64 {
	const api_tuple_Cell_f64 *ptr;
	size_t len;
	void *owner;
} api_vec_tuple_Cell_f64;
void api_vec_tuple_Cell_f64_free(api_vec_tuple_Cell_f64 vec);
typedef struct api_tuple_Cell_u32 {
	api_Cell _0;
	uint32_t _1;
} api_tuple_Cell_u32;
typedef struct api_vec_tuple_Cell_u32 {
	const api_tuple_Cell_u32 *ptr;
	size_t len;
	void *owner;
} api_vec_tuple_Cell_u32;
void api_vec_tuple_Cell_u32_free(api_vec_tuple_Cell_u32 vec);
typedef struct api_tuple_Counter_Refusal {
	api_Counter *_0;
	api_Refusal *_1;
} api_tuple_Counter_Refusal;
typedef struct api_vec_tuple_Counter_Refusal {
	const api_tuple_Counter_Refusal *ptr;
	size_t len;
	void *owner;
} api_vec_tuple_Counter_Refusal;
void api_vec_tuple_Counter_Refusal_free(api_vec_tuple_Counter_Refusal vec);
typedef struct api_tuple_Key_u32 {
	api_Key *_0;
	uint32_t _1;
} api_tuple_Key_u32;
typedef struct api_vec_tuple_Key_u32 {
	const api_tuple_Key_u32 *ptr;
	size_t len;
	void *owner;
} api_vec_tuple_Key_u32;
void api_vec_tuple_Key_u32_free(api_vec_tuple_Key_u32 vec);
typedef struct api_tuple_Key_vec_u32 {
	api_Key *_0;
	api_vec_u32 _1;
} api_tuple_Key_vec_u32;
typedef struct api_vec_tuple_Key_vec_u32 {
	const api_tuple_Key_vec_u32 *ptr;
	size_t len;
	void *owner;
} api_vec_tuple_Key_vec_u32;
void api_vec_tuple_Key_vec_u32_free(api_vec_tuple_Key_vec_u32 vec);
typedef struct api_tuple_Tagged_u32 {
	api_Tagged _0;
	uint32_t _1;
} api_tuple_Tagged_u32;
typedef struct api_vec_tuple_Tagged_u32 {
	const api_tuple_Tagged_u32 *ptr;
	size_t len;
	void *owner;
} api_vec_tuple_Tagged_u32;
void api_vec_tuple_Tagged_u32_free(api_vec_tuple_Tagged_u32 vec);
typedef struct api_tuple_UniqueKey_u32 {
	api_UniqueKey *_0;
	uint32_t _1;
} api_tuple_UniqueKey_u32;
typedef struct api_vec_tuple_UniqueKey_u32 {
	const api_tuple_UniqueKey_u32 *ptr;
	size_t len;
	void *owner;
} api_vec_tuple_UniqueKey_u32;
void api_vec_tuple_UniqueKey_u32_free(api_vec_tuple_UniqueKey_u32 vec);
typedef struct api_tuple_duration_non_zero_u32_u128_i128 {
	std_duration _0;
	uint32_t _1;
	std_u128 _2;
	std_u128 _3;
} api_tuple_duration_non_zero_u32_u128_i128;
typedef struct api_vec_tuple_duration_non_zero_u32_u128_i128 {
	const api_tuple_duration_non_zero_u32_u128_i128 *ptr;
	size_t len;
	void *owner;
} api_vec_tuple_duration_non_zero_u32_u128_i128;
void api_vec_tuple_duration_non_zero_u32_u128_i128_free(api_vec_tuple_duration_non_zero_u32_u128_i128 vec);
typedef struct api_option_Tagged {
	bool some;
	api_Tagged value;
} api_option_Tagged;
typedef struct api_tuple_option_Tagged_vec_Tagged {
	api_option_Tagged _0;
	api_vec_Tagged _1;
} api_tuple_option_Tagged_vec_Tagged;
typedef struct api_vec_tuple_option_Tagged_vec_Tagged {
	const api_tuple_option_Tagged_vec_Tagged *ptr;
	size_t len;
	void *owner;
} api_vec_tuple_option_Tagged_vec_Tagged;
void api_vec_tuple_option_Tagged_vec_Tagged_free(api_vec_tuple_option_Tagged_vec_Tagged vec);
typedef struct api_tuple_string_Counter {
	std_buf _0;
	api_Counter *_1;
} api_tuple_string_Counter;
typedef struct api_vec_tuple_string_Counter {
	const api_tuple_string_Counter *ptr;
	size_t len;
	void *owner;
} api_vec_tuple_string_Counter;
void api_vec_tuple_string_Counter_free(api_vec_tuple_string_Counter vec);
typedef struct api_tuple_string_Json {
	std_buf _0;
	api_Json *_1;
} api_tuple_string_Json;
typedef struct api_vec_tuple_string_Json {
	const api_tuple_string_Json *ptr;
	size_t len;
	void *owner;
} api_vec_tuple_string_Json;
void api_vec_tuple_string_Json_free(api_vec_tuple_string_Json vec);
typedef struct api_tuple_string_Point {
	std_buf _0;
	api_Point _1;
} api_tuple_string_Point;
typedef struct api_vec_tuple_string_Point {
	const api_tuple_string_Point *ptr;
	size_t len;
	void *owner;
} api_vec_tuple_string_Point;
void api_vec_tuple_string_Point_free(api_vec_tuple_string_Point vec);
typedef struct api_tuple_string_Shape_Point {
	std_buf _0;
	api_Shape _1;
	api_Point _2;
} api_tuple_string_Shape_Point;
typedef struct api_vec_tuple_string_Shape_Point {
	const api_tuple_string_Shape_Point *ptr;
	size_t len;
	void *owner;
} api_vec_tuple_string_Shape_Point;
void api_vec_tuple_string_Shape_Point_free(api_vec_tuple_string_Shape_Point vec);
typedef struct api_tuple_string_Ticket {
	std_buf _0;
	api_Ticket _1;
} api_tuple_string_Ticket;
typedef struct api_vec_tuple_string_Ticket {
	const api_tuple_string_Ticket *ptr;
	size_t len;
	void *owner;
} api_vec_tuple_string_Ticket;
void api_vec_tuple_string_Ticket_free(api_vec_tuple_string_Ticket vec);
typedef struct api_tuple_string_string {
	std_buf _0;
	std_buf _1;
} api_tuple_string_string;
typedef struct api_vec_tuple_string_string {
	const api_tuple_string_string *ptr;
	size_t len;
	void *owner;
} api_vec_tuple_string_string;
void api_vec_tuple_string_string_free(api_vec_tuple_string_string vec);
typedef struct api_tuple_string_u32 {
	std_buf _0;
	uint32_t _1;
} api_tuple_string_u32;
typedef struct api_vec_tuple_string_u32 {
	const api_tuple_string_u32 *ptr;
	size_t len;
	void *owner;
} api_vec_tuple_string_u32;
void api_vec_tuple_string_u32_free(api_vec_tuple_string_u32 vec);
typedef struct api_tuple_u32_string {
	uint32_t _0;
	std_buf _1;
} api_tuple_u32_string;
typedef struct api_vec_tuple_u32_string {
	const api_tuple_u32_string *ptr;
	size_t len;
	void *owner;
} api_vec_tuple_u32_string;
void api_vec_tuple_u32_string_free(api_vec_tuple_u32_string vec);
typedef struct api_tuple_u32_u32 {
	uint32_t _0;
	uint32_t _1;
} api_tuple_u32_u32;
typedef struct api_vec_tuple_u32_u32 {
	const api_tuple_u32_u32 *ptr;
	size_t len;
	void *owner;
} api_vec_tuple_u32_u32;
void api_vec_tuple_u32_u32_free(api_vec_tuple_u32_u32 vec);
typedef struct api_tuple_u32_vec_tuple_u32_u32 {
	uint32_t _0;
	api_vec_tuple_u32_u32 _1;
} api_tuple_u32_vec_tuple_u32_u32;
typedef struct api_vec_tuple_u32_vec_tuple_u32_u32 {
	const api_tuple_u32_vec_tuple_u32_u32 *ptr;
	size_t len;
	void *owner;
} api_vec_tuple_u32_vec_tuple_u32_u32;
void api_vec_tuple_u32_vec_tuple_u32_u32_free(api_vec_tuple_u32_vec_tuple_u32_u32 vec);
typedef struct api_tuple_vec_string_vec_string {
	api_vec_string _0;
	api_vec_string _1;
} api_tuple_vec_string_vec_string;
typedef struct api_vec_tuple_vec_string_vec_string {
	const api_tuple_vec_string_vec_string *ptr;
	size_t len;
	void *owner;
} api_vec_tuple_vec_string_vec_string;
void api_vec_tuple_vec_string_vec_string_free(api_vec_tuple_vec_string_vec_string vec);
typedef struct api_option_u32 {
	bool some;
	uint32_t value;
} api_option_u32;
typedef struct api_option_option_u32 {
	bool some;
	api_option_u32 value;
} api_option_option_u32;
typedef struct api_tuple_vec_u32_option_option_u32_result_u32_string_socket_addr {
	api_vec_u32 _0;
	api_option_option_u32 _1;
	api_result_u32_string _2;
	std_socket_addr _3;
} api_tuple_vec_u32_option_option_u32_result_u32_string_socket_addr;
typedef struct api_vec_tuple_vec_u32_option_option_u32_result_u32_string_socket_addr {
	const api_tuple_vec_u32_option_option_u32_result_u32_string_socket_addr *ptr;
	size_t len;
	void *owner;
} api_vec_tuple_vec_u32_option_option_u32_result_u32_string_socket_addr;
void api_vec_tuple_vec_u32_option_option_u32_result_u32_string_socket_addr_free(api_vec_tuple_vec_u32_option_option_u32_result_u32_string_socket_addr vec);
typedef struct api_tuple_vec_u32_path {
	api_vec_u32 _0;
	std_buf _1;
} api_tuple_vec_u32_path;
typedef struct api_vec_tuple_vec_u32_path {
	const api_tuple_vec_u32_path *ptr;
	size_t len;
	void *owner;
} api_vec_tuple_vec_u32_path;
void api_vec_tuple_vec_u32_path_free(api_vec_tuple_vec_u32_path vec);
typedef struct api_vec_u16 {
	const uint16_t *ptr;
	size_t len;
	void *owner;
} api_vec_u16;
void api_vec_u16_free(api_vec_u16 vec);
typedef struct api_vec_u64 {
	const uint64_t *ptr;
	size_t len;
	void *owner;
} api_vec_u64;
void api_vec_u64_free(api_vec_u64 vec);
typedef struct api_vec_vec_Key {
	const api_vec_Key *ptr;
	size_t len;
	void *owner;
} api_vec_vec_Key;
void api_vec_vec_Key_free(api_vec_vec_Key vec);
typedef struct api_vec_vec_Tagged {
	const api_vec_Tagged *ptr;
	size_t len;
	void *owner;
} api_vec_vec_Tagged;
void api_vec_vec_Tagged_free(api_vec_vec_Tagged vec);
typedef struct api_vec_vec_UniqueKey {
	const api_vec_UniqueKey *ptr;
	size_t len;
	void *owner;
} api_vec_vec_UniqueKey;
void api_vec_vec_UniqueKey_free(api_vec_vec_UniqueKey vec);
typedef struct api_vec_vec_option_vec_u32 {
	const api_vec_option_vec_u32 *ptr;
	size_t len;
	void *owner;
} api_vec_vec_option_vec_u32;
void api_vec_vec_option_vec_u32_free(api_vec_vec_option_vec_u32 vec);
typedef struct api_vec_vec_path {
	const api_vec_path *ptr;
	size_t len;
	void *owner;
} api_vec_vec_path;
void api_vec_vec_path_free(api_vec_vec_path vec);
typedef struct api_vec_vec_tuple_Cell_u32 {
	const api_vec_tuple_Cell_u32 *ptr;
	size_t len;
	void *owner;
} api_vec_vec_tuple_Cell_u32;
void api_vec_vec_tuple_Cell_u32_free(api_vec_vec_tuple_Cell_u32 vec);
typedef struct api_vec_vec_tuple_path_u32 {
	const api_vec_tuple_path_u32 *ptr;
	size_t len;
	void *owner;
} api_vec_vec_tuple_path_u32;
void api_vec_vec_tuple_path_u32_free(api_vec_vec_tuple_path_u32 vec);
typedef struct api_vec_vec_tuple_vec_u32_path {
	const api_vec_tuple_vec_u32_path *ptr;
	size_t len;
	void *owner;
} api_vec_vec_tuple_vec_u32_path;
void api_vec_vec_tuple_vec_u32_path_free(api_vec_vec_tuple_vec_u32_path vec);
typedef struct api_vec_vec_u32 {
	const api_vec_u32 *ptr;
	size_t len;
	void *owner;
} api_vec_vec_u32;
void api_vec_vec_u32_free(api_vec_vec_u32 vec);
typedef struct api_vec_vec_vec_tuple_vec_u32_path {
	const api_vec_vec_tuple_vec_u32_path *ptr;
	size_t len;
	void *owner;
} api_vec_vec_vec_tuple_vec_u32_path;
void api_vec_vec_vec_tuple_vec_u32_path_free(api_vec_vec_vec_tuple_vec_u32_path vec);
typedef struct api_vec_vec_vec_u32 {
	const api_vec_vec_u32 *ptr;
	size_t len;
	void *owner;
} api_vec_vec_vec_u32;
void api_vec_vec_vec_u32_free(api_vec_vec_vec_u32 vec);
typedef struct api_bound_isize {
	std_bound kind;
	ptrdiff_t value;
} api_bound_isize;
typedef struct api_range_u64 {
	uint64_t start;
	uint64_t end;
} api_range_u64;
typedef struct api_range_usize {
	size_t start;
	size_t end;
} api_range_usize;
typedef struct api_array_u8_3 {
	uint8_t items[3];
} api_array_u8_3;
typedef struct api_option_Badged {
	bool some;
	api_Badged value;
} api_option_Badged;
typedef struct api_option_Level {
	bool some;
	api_Level value;
} api_option_Level;
typedef struct api_Moment {
	uint64_t opaque[2];
} api_Moment;
typedef struct api_option_Moment {
	bool some;
	api_Moment value;
} api_option_Moment;
typedef struct api_Packet {
	uint32_t seq;
	std_buf payload;
} api_Packet;
typedef struct api_PacketBatch {
	api_Packet packet;
	api_vec_string parts;
	api_vec_u16 tail;
} api_PacketBatch;
typedef struct api_option_PacketBatch {
	bool some;
	api_PacketBatch value;
} api_option_PacketBatch;
typedef struct api_Reading {
	bool ok;
	float level;
	double ratio;
	uint32_t mark;
	api_Shape shape;
	api_Point at;
	std_buf note;
	uint64_t count;
	int8_t offset;
	size_t len;
	uint16_t tag;
} api_Reading;
typedef struct api_option_Reading {
	bool some;
	api_Reading value;
} api_option_Reading;
typedef struct api_option_Seat {
	bool some;
	api_Seat value;
} api_option_Seat;
typedef struct api_option_Shape {
	bool some;
	api_Shape value;
} api_option_Shape;
typedef struct api_Stamp {
	uint64_t opaque[1];
} api_Stamp;
typedef struct api_option_Stamp {
	bool some;
	api_Stamp value;
} api_option_Stamp;
typedef struct api_option_char {
	bool some;
	uint32_t value;
} api_option_char;
typedef struct api_option_i32 {
	bool some;
	int32_t value;
} api_option_i32;
typedef struct api_option_non_zero_u64 {
	bool some;
	uint64_t value;
} api_option_non_zero_u64;
typedef struct api_option_option_bytes {
	bool some;
	std_buf value;
} api_option_option_bytes;
typedef struct api_option_option_string {
	bool some;
	std_buf value;
} api_option_option_string;
typedef struct api_option_option_vec_Cell {
	bool some;
	api_vec_Cell value;
} api_option_option_vec_Cell;
typedef struct api_polar_Point {
	uint8_t turns;
	uint32_t distance;
} api_polar_Point;
typedef struct api_option_polar_Point {
	bool some;
	api_polar_Point value;
} api_option_polar_Point;
typedef struct api_result_string_string {
	bool ok;
	std_buf value;
	std_buf error;
} api_result_string_string;
typedef struct api_option_result_string_string {
	bool some;
	api_result_string_string value;
} api_option_result_string_string;
typedef struct api_tuple_Counter {
	api_Counter *_0;
} api_tuple_Counter;
typedef struct api_option_tuple_Counter {
	bool some;
	api_tuple_Counter value;
} api_option_tuple_Counter;
typedef struct api_option_tuple_Counter_Refusal {
	bool some;
	api_tuple_Counter_Refusal value;
} api_option_tuple_Counter_Refusal;
typedef struct api_tuple_Counter_vec_tuple_u32_string {
	api_Counter *_0;
	api_vec_tuple_u32_string _1;
} api_tuple_Counter_vec_tuple_u32_string;
typedef struct api_option_tuple_Counter_vec_tuple_u32_string {
	bool some;
	api_tuple_Counter_vec_tuple_u32_string value;
} api_option_tuple_Counter_vec_tuple_u32_string;
typedef struct api_tuple_option_u32 {
	api_option_u32 _0;
} api_tuple_option_u32;
typedef struct api_option_tuple_option_u32 {
	bool some;
	api_tuple_option_u32 value;
} api_option_tuple_option_u32;
typedef struct api_tuple_string {
	std_buf _0;
} api_tuple_string;
typedef struct api_option_tuple_string {
	bool some;
	api_tuple_string value;
} api_option_tuple_string;
typedef struct api_tuple_string_Shape {
	std_buf _0;
	api_Shape _1;
} api_tuple_string_Shape;
typedef struct api_option_tuple_string_Shape {
	bool some;
	api_tuple_string_Shape value;
} api_option_tuple_string_Shape;
typedef struct api_tuple_u8_u16 {
	uint8_t _0;
	uint16_t _1;
} api_tuple_u8_u16;
typedef struct api_tuple_tuple_u8_u16_u32 {
	api_tuple_u8_u16 _0;
	uint32_t _1;
} api_tuple_tuple_u8_u16_u32;
typedef struct api_option_tuple_tuple_u8_u16_u32 {
	bool some;
	api_tuple_tuple_u8_u16_u32 value;
} api_option_tuple_tuple_u8_u16_u32;
typedef struct api_tuple_u8_u16_u32 {
	uint8_t _0;
	uint16_t _1;
	uint32_t _2;
} api_tuple_u8_u16_u32;
typedef struct api_tuple_tuple_u8_u16_u32_ {
	api_tuple_u8_u16_u32 _0;
} api_tuple_tuple_u8_u16_u32_;
typedef struct api_option_tuple_tuple_u8_u16_u32_ {
	bool some;
	api_tuple_tuple_u8_u16_u32_ value;
} api_option_tuple_tuple_u8_u16_u32_;
typedef struct api_tuple_u8_i16_u32_u64 {
	uint8_t _0;
	int16_t _1;
	uint32_t _2;
	uint64_t _3;
} api_tuple_u8_i16_u32_u64;
typedef struct api_option_tuple_u8_i16_u32_u64 {
	bool some;
	api_tuple_u8_i16_u32_u64 value;
} api_option_tuple_u8_i16_u32_u64;
typedef struct api_tuple_usize_usize {
	size_t _0;
	size_t _1;
} api_tuple_usize_usize;
typedef struct api_option_tuple_usize_usize {
	bool some;
	api_tuple_usize_usize value;
} api_option_tuple_usize_usize;
typedef struct api_option_u128 {
	bool some;
	std_u128 value;
} api_option_u128;
typedef struct api_option_u64 {
	bool some;
	uint64_t value;
} api_option_u64;
typedef enum api_Choice_tag {
	API_CHOICE_EMPTY = 0,
	API_CHOICE_PICKED = 1,
} api_Choice_tag;
typedef struct api_Choice_Picked {
	api_Mark *_0;
} api_Choice_Picked;
typedef struct api_Choice {
	api_Choice_tag tag;
	union {
		api_Choice_Picked picked;
	};
} api_Choice;
typedef struct api_tuple_Counter_Mark_Seat_Choice {
	api_Counter *_0;
	api_Mark *_1;
	api_Seat _2;
	api_Choice _3;
} api_tuple_Counter_Mark_Seat_Choice;
typedef struct api_tuple_Counter_bytes {
	api_Counter *_0;
	std_buf _1;
} api_tuple_Counter_bytes;
typedef struct api_tuple_Counter_u32 {
	api_Counter *_0;
	uint32_t _1;
} api_tuple_Counter_u32;
typedef struct api_tuple_Counter_tuple_Counter_u32 {
	api_Counter *_0;
	api_tuple_Counter_u32 _1;
} api_tuple_Counter_tuple_Counter_u32;
typedef struct api_tuple_Mark_bytes {
	api_Mark *_0;
	std_buf _1;
} api_tuple_Mark_bytes;
typedef struct api_tuple_bytes {
	std_buf _0;
} api_tuple_bytes;
typedef struct api_tuple_bytes_Refusal {
	std_buf _0;
	api_Refusal *_1;
} api_tuple_bytes_Refusal;
typedef struct api_tuple_bytes_u32 {
	std_buf _0;
	uint32_t _1;
} api_tuple_bytes_u32;
typedef struct api_tuple_u32_Counter {
	uint32_t _0;
	api_Counter *_1;
} api_tuple_u32_Counter;
typedef struct api_tuple_u32_option_Badge {
	uint32_t _0;
	api_Badge *_1;
} api_tuple_u32_option_Badge;
typedef struct api_tuple_u32_vec_Cell {
	uint32_t _0;
	api_vec_Cell _1;
} api_tuple_u32_vec_Cell;
typedef struct api_result_vec_Cell_string {
	bool ok;
	api_vec_Cell value;
	std_buf error;
} api_result_vec_Cell_string;
typedef struct api_Parcel {
	api_Mark *mark;
	std_buf payload;
} api_Parcel;
typedef struct api_Needle_f32 {
	float level;
} api_Needle_f32;
typedef struct api_Score {
	uint64_t opaque[1];
} api_Score;
typedef struct api_Weighted {
	api_Score score;
	uint32_t weight;
} api_Weighted;
typedef struct api_Stamped {
	api_Stamp at;
	uint32_t count;
} api_Stamped;
typedef struct api_CancellationError {
	uint32_t code;
} api_CancellationError;
typedef struct api_Hasher {
	uint8_t seed;
} api_Hasher;
typedef struct api_Size {
	uint32_t width;
	uint32_t height;
} api_Size;
typedef struct api_Note {
	std_buf text;
} api_Note;
typedef struct api_Packaged {
	uint32_t api;
} api_Packaged;
typedef struct api_Atlas {
	api_vec_tuple_string_Point points;
	api_vec_u32 ids;
} api_Atlas;
typedef struct api_Span {
	api_tuple_u32_u32 bounds;
	api_option_tuple_string_Shape named;
} api_Span;
typedef struct api_Window {
	api_range_u64 range;
	api_bound_u64 end;
} api_Window;
typedef struct api_LongArray {
	uint64_t opaque[2];
} api_LongArray;
typedef struct api_JvmField {
	uint32_t n;
} api_JvmField;
typedef struct api_JvmStatic {
	uint32_t n;
} api_JvmStatic;
typedef struct api_OptIn {
	uint32_t n;
} api_OptIn;
typedef struct api_Wide {
	uint64_t opaque[128];
} api_Wide;
typedef struct api_Clocked {
	api_Moment at;
	uint32_t count;
} api_Clocked;
typedef struct api_Rated {
	uint64_t opaque[2];
} api_Rated;
typedef struct api_Hits {
	uint64_t opaque[2];
} api_Hits;
typedef struct api_Regs {
	uint8_t opaque[20];
} api_Regs;
typedef struct api_Extent {
	uint64_t opaque[2];
} api_Extent;
typedef struct api_MaybeBadged {
	api_Badge *badge;
} api_MaybeBadged;
typedef struct api_Loose {
	uint32_t opaque[2];
} api_Loose;
typedef struct api_PlainFields {
	uint64_t n;
	bool on;
} api_PlainFields;
typedef struct api_Pair_Size_u8 {
	api_Size left;
	uint8_t right;
} api_Pair_Size_u8;
typedef struct api_Pair_non_zero_u16 {
	uint16_t left;
	uint16_t right;
} api_Pair_non_zero_u16;
typedef struct api_Pair_u32 {
	uint32_t left;
	uint32_t right;
} api_Pair_u32;
typedef struct api_Pair_u8_Size {
	uint8_t left;
	api_Size right;
} api_Pair_u8_Size;
typedef struct api_Right_u8 {
	uint8_t value;
} api_Right_u8;
typedef struct api_Left_Right_u8 {
	api_Right_u8 value;
} api_Left_Right_u8;
typedef struct api_Left_u8 {
	uint8_t value;
} api_Left_u8;
typedef struct api_Right_Left_u8 {
	api_Left_u8 value;
} api_Right_Left_u8;
typedef struct api_Inner_u8 {
	uint8_t value;
} api_Inner_u8;
typedef struct api_Boxed_u16 {
	uint16_t value;
} api_Boxed_u16;
typedef struct api_Boxed_u8 {
	uint8_t value;
} api_Boxed_u8;
typedef struct api_LogCount {
	uint32_t kept;
} api_LogCount;
typedef struct api_Wrap_u32 {
	uint32_t value;
} api_Wrap_u32;
typedef struct api_PolarTurn {
	uint8_t whole;
} api_PolarTurn;
typedef struct api_Peer {
	std_socket_addr addr;
	api_vec_string names;
} api_Peer;
typedef struct api_Shadowed {
	api_vec_i32 other;
	uint8_t a;
	uint8_t b;
} api_Shadowed;
typedef struct api_Numbers {
	api_vec_u16 u16s;
	api_vec_u32 u32s;
	api_vec_u64 u64s;
	api_vec_i8 i8s;
	api_vec_i16 i16s;
	api_vec_i32 i32s;
	api_vec_i64 i64s;
	api_vec_f32 f32s;
	api_vec_f64 f64s;
	api_vec_i32 some;
} api_Numbers;
typedef struct api_Measure {
	double value;
	api_Numbers numbers;
} api_Measure;
typedef struct api_Limits_bytes {
	std_buf low;
	std_buf high;
} api_Limits_bytes;
typedef struct api_Limits_duration {
	std_duration low;
	std_duration high;
} api_Limits_duration;
typedef struct api_Page {
	uint32_t size;
} api_Page;
typedef struct api_Booth {
	api_Mark *mark;
} api_Booth;
typedef struct api_Cancelled {
	uint8_t step;
} api_Cancelled;
typedef struct api_StartSeekable {
	uint64_t at;
} api_StartSeekable;
typedef struct api_DoubleArray {
	uint32_t len;
} api_DoubleArray;
typedef struct api_NonZeros {
	uint8_t u8;
	uint16_t u16;
	uint32_t u32;
	uint64_t u64;
	size_t usize;
	int8_t i8;
	int16_t i16;
	int32_t i32;
	int64_t i64;
	ptrdiff_t isize;
} api_NonZeros;
typedef struct api_a {
	uint8_t b;
} api_a;
typedef struct api_Qualifiers {
	double api;
	double kotlin;
} api_Qualifiers;
typedef struct api_Version {
	uint16_t major;
	uint16_t minor;
} api_Version;
typedef struct api_Spot {
	uint32_t x;
	uint32_t y;
} api_Spot;
typedef struct api_Deprecated {
	bool on;
	uint32_t lower;
	bool deprecated;
} api_Deprecated;
typedef struct api_Dial {
	uint64_t level;
	uint64_t before;
} api_Dial;
typedef struct api_Knob {
	uint64_t level;
} api_Knob;
typedef struct api_Walk {
	uint32_t taken;
	std_buf last;
} api_Walk;
typedef enum api_Marks_tag {
	API_MARKS_BLANK = 0,
	API_MARKS_CELLS = 1,
} api_Marks_tag;
typedef struct api_Marks_Cells {
	api_vec_Cell _0;
} api_Marks_Cells;
typedef struct api_Marks {
	api_Marks_tag tag;
	union {
		api_Marks_Cells cells;
	};
} api_Marks;
typedef struct api_Grid {
	api_vec_tuple_string_u32 named;
	api_vec_tuple_Cell_u32 cells;
	api_vec_Cell marked;
	api_vec_tuple_u32_vec_tuple_u32_u32 links;
	api_vec_vec_tuple_Cell_u32 layers;
	api_vec_tuple_Cell_f64 weights;
	api_vec_Cell spare;
	api_option_option_vec_Cell layered;
	api_result_vec_Cell_string outcome;
	api_tuple_u32_vec_Cell pair;
	api_vec_Cell path;
	api_Marks marks;
} api_Grid;
typedef struct api_Word {
	uint64_t opaque[1];
} api_Word;
typedef struct api_polar_Turn {
	uint8_t part;
} api_polar_Turn;
typedef struct api_macros_Streams {
	uint8_t stdin_;
	uint8_t stdout_;
	uint8_t stderr_;
	uint8_t errno_;
} api_macros_Streams;
typedef struct api_clash_TONE {
	uint8_t db;
} api_clash_TONE;
typedef struct api_clash_Span {
	uint32_t width;
} api_clash_Span;
typedef struct api_clash_Any {
	std_buf type_url;
} api_clash_Any;
typedef struct api_clash_Break {
	uint8_t _0;
} api_clash_Break;
typedef struct api_clash_Malformed {
	uint8_t at;
} api_clash_Malformed;
typedef struct api_clash_Described {
	uint8_t description;
	uint8_t debug_description;
} api_clash_Described;
typedef struct api_clash_Errno {
	int32_t errno_;
} api_clash_Errno;
typedef struct api_clash_Escaped {
	uint8_t new_;
} api_clash_Escaped;
typedef struct api_clash_Underscored {
	uint8_t new_2;
	uint8_t new_;
	uint8_t debug;
	uint8_t default_;
} api_clash_Underscored;
typedef struct api_tls_policy_Lifetime {
	uint32_t seconds;
} api_tls_policy_Lifetime;
typedef struct api_IoErrorKind {
	uint8_t opaque[1];
} api_IoErrorKind;
typedef struct api_Core {
	uint32_t id;
} api_Core;
typedef enum api_Array_tag {
	API_ARRAY_U8X4 = 0,
} api_Array_tag;
typedef struct api_Array_U8x4 {
	uint8_t _0;
} api_Array_U8x4;
typedef struct api_Array {
	api_Array_tag tag;
	union {
		api_Array_U8x4 u8x4;
	};
} api_Array;
typedef enum api_Platform_tag {
	API_PLATFORM_WASM = 0,
	API_PLATFORM_NATIVE = 1,
} api_Platform_tag;
typedef struct api_Platform_Wasm {
	uint32_t bits;
} api_Platform_Wasm;
typedef struct api_Platform_Native {
	uint32_t _0;
} api_Platform_Native;
typedef struct api_Platform {
	api_Platform_tag tag;
	union {
		api_Platform_Wasm wasm;
		api_Platform_Native native;
	};
} api_Platform;
typedef enum api_Placement_tag {
	API_PLACEMENT_ANYWHERE = 0,
	API_PLACEMENT_PINNED = 1,
} api_Placement_tag;
typedef struct api_Placement_Pinned {
	api_Core _0;
} api_Placement_Pinned;
typedef struct api_Placement {
	api_Placement_tag tag;
	union {
		api_Placement_Pinned pinned;
	};
} api_Placement;
typedef enum api_Event_tag {
	API_EVENT_MOVED = 0,
	API_EVENT_NAMED = 1,
	API_EVENT_DONE = 2,
} api_Event_tag;
typedef struct api_Event_Moved {
	api_Point _0;
} api_Event_Moved;
typedef struct api_Event_Named {
	std_buf name;
} api_Event_Named;
typedef struct api_Event {
	api_Event_tag tag;
	union {
		api_Event_Moved moved;
		api_Event_Named named;
	};
} api_Event;
typedef enum api_Clash_tag {
	API_CLASH_POINT = 0,
	API_CLASH_SHAPE = 1,
	API_CLASH_EVENT = 2,
	API_CLASH_DOUBLE = 3,
	API_CLASH_FLOAT = 4,
	API_CLASH_STRING = 5,
	API_CLASH_INT = 6,
	API_CLASH_BOOLEAN = 7,
	API_CLASH_NATIVE = 8,
	API_CLASH_BYTES = 9,
	API_CLASH_ANY = 10,
	API_CLASH_UNIT = 11,
	API_CLASH_WAKER = 12,
	API_CLASH_MUT = 13,
	API_CLASH_PAIR = 14,
	API_CLASH_STAMP = 15,
	API_CLASH_MOMENT = 16,
} api_Clash_tag;
typedef struct api_Clash_Point {
	api_Point _0;
} api_Clash_Point;
typedef struct api_Clash_Shape {
	api_Shape _0;
} api_Clash_Shape;
typedef struct api_Clash_Event {
	api_Event _0;
} api_Clash_Event;
typedef struct api_Clash_Double {
	double _0;
} api_Clash_Double;
typedef struct api_Clash_Float {
	float _0;
} api_Clash_Float;
typedef struct api_Clash_String {
	std_buf _0;
} api_Clash_String;
typedef struct api_Clash_Int {
	int32_t _0;
} api_Clash_Int;
typedef struct api_Clash_Boolean {
	bool _0;
} api_Clash_Boolean;
typedef struct api_Clash_Native {
	uint32_t _0;
} api_Clash_Native;
typedef struct api_Clash_Bytes {
	std_buf _0;
} api_Clash_Bytes;
typedef struct api_Clash_Pair {
	uint8_t _0;
	uint8_t _1;
} api_Clash_Pair;
typedef struct api_Clash_Stamp {
	int64_t _0;
} api_Clash_Stamp;
typedef struct api_Clash_Moment {
	api_Moment _0;
} api_Clash_Moment;
typedef struct api_Clash {
	api_Clash_tag tag;
	union {
		api_Clash_Point point;
		api_Clash_Shape shape;
		api_Clash_Event event;
		api_Clash_Double double_;
		api_Clash_Float float_;
		api_Clash_String string;
		api_Clash_Int int_;
		api_Clash_Boolean boolean;
		api_Clash_Native native;
		api_Clash_Bytes bytes;
		api_Clash_Pair pair;
		api_Clash_Stamp stamp;
		api_Clash_Moment moment;
	};
} api_Clash;
typedef enum api_Stage_tag {
	API_STAGE_INIT = 0,
	API_STAGE_DONE = 1,
} api_Stage_tag;
typedef struct api_Stage_Init {
	uint32_t _0;
} api_Stage_Init;
typedef struct api_Stage {
	api_Stage_tag tag;
	union {
		api_Stage_Init init;
	};
} api_Stage;
typedef enum api_Error_tag {
	API_ERROR_UNDERFLOW = 0,
	API_ERROR_OVERFLOW = 1,
} api_Error_tag;
typedef struct api_Error_Underflow {
	uint64_t by;
} api_Error_Underflow;
typedef struct api_Error {
	api_Error_tag tag;
	union {
		api_Error_Underflow underflow;
	};
} api_Error;
typedef enum api_Badging_tag {
	API_BADGING_BLANK = 0,
	API_BADGING_BADGE = 1,
} api_Badging_tag;
typedef struct api_Badging_Badge {
	api_Badge *_0;
} api_Badging_Badge;
typedef struct api_Badging {
	api_Badging_tag tag;
	union {
		api_Badging_Badge badge;
	};
} api_Badging;
typedef enum api_Labelled_tag {
	API_LABELLED_TAGGED = 0,
	API_LABELLED_BARE = 1,
} api_Labelled_tag;
typedef struct api_Labelled_Tagged {
	uint32_t tag;
} api_Labelled_Tagged;
typedef struct api_Labelled {
	api_Labelled_tag tag;
	union {
		api_Labelled_Tagged tagged;
	};
} api_Labelled;
typedef enum api_b_tag {
	API_B_ONE = 0,
	API_B_TWO = 1,
} api_b_tag;
typedef struct api_b_Two {
	uint8_t _0;
} api_b_Two;
typedef struct api_b {
	api_b_tag tag;
	union {
		api_b_Two two;
	};
} api_b;
typedef enum api_Builtin_tag {
	API_BUILTIN_ANY = 0,
	API_BUILTIN_BOOLEAN = 1,
	API_BUILTIN_INT = 2,
	API_BUILTIN_NATIVE = 3,
} api_Builtin_tag;
typedef struct api_Builtin_Any {
	api_vec_i32 _0;
} api_Builtin_Any;
typedef struct api_Builtin_Boolean {
	double _0;
} api_Builtin_Boolean;
typedef struct api_Builtin_Int {
	double _0;
} api_Builtin_Int;
typedef struct api_Builtin_Native {
	double _0;
} api_Builtin_Native;
typedef struct api_Builtin {
	api_Builtin_tag tag;
	union {
		api_Builtin_Any any;
		api_Builtin_Boolean boolean;
		api_Builtin_Int int_;
		api_Builtin_Native native;
	};
} api_Builtin;
typedef enum api_Rank_tag {
	API_RANK_UNRANKED = 0,
	API_RANK_RANKED = 1,
} api_Rank_tag;
typedef struct api_Rank_Ranked {
	uint8_t compare;
	uint8_t partial_compare;
	uint8_t compare_to;
	uint8_t partial_compare_to;
} api_Rank_Ranked;
typedef struct api_Rank {
	api_Rank_tag tag;
	union {
		api_Rank_Ranked ranked;
	};
} api_Rank;
typedef enum api_Lamp_tag {
	API_LAMP_OFF = 0,
	API_LAMP_ON = 1,
} api_Lamp_tag;
typedef struct api_Lamp_On {
	uint8_t level;
} api_Lamp_On;
typedef struct api_Lamp {
	api_Lamp_tag tag;
	union {
		api_Lamp_On on;
	};
} api_Lamp;
typedef enum api_clash_Candidate_tag {
	API_CLASH_CANDIDATE_NONE = 0,
	API_CLASH_CANDIDATE_MATCH = 1,
} api_clash_Candidate_tag;
typedef struct api_clash_Candidate_Match {
	uint8_t _0;
} api_clash_Candidate_Match;
typedef struct api_clash_Candidate {
	api_clash_Candidate_tag tag;
	union {
		api_clash_Candidate_Match match;
	};
} api_clash_Candidate;
typedef enum api_clash_Tag_tag {
	API_CLASH_TAG_APPLICATION = 0,
	API_CLASH_TAG_PRIVATE = 1,
} api_clash_Tag_tag;
typedef struct api_clash_Tag_Application {
	uint32_t number;
} api_clash_Tag_Application;
typedef struct api_clash_Tag_Private {
	uint32_t number;
} api_clash_Tag_Private;
typedef struct api_clash_Tag {
	api_clash_Tag_tag tag;
	union {
		api_clash_Tag_Application application;
		api_clash_Tag_Private private_;
	};
} api_clash_Tag;
typedef enum api_clash_Change_tag {
	API_CLASH_CHANGE_SET = 0,
	API_CLASH_CHANGE_CLEAR = 1,
} api_clash_Change_tag;
typedef struct api_clash_Change_Set {
	uint8_t new_2;
	uint8_t new_;
} api_clash_Change_Set;
typedef struct api_clash_Change {
	api_clash_Change_tag tag;
	union {
		api_clash_Change_Set set;
	};
} api_clash_Change;
typedef enum api_clash_Tank_tag {
	API_CLASH_TANK_T_OUTPUT = 0,
	API_CLASH_TANK_EMPTY = 1,
} api_clash_Tank_tag;
typedef struct api_clash_Tank_TOutput {
	uint8_t _0;
} api_clash_Tank_TOutput;
typedef struct api_clash_Tank {
	api_clash_Tank_tag tag;
	union {
		api_clash_Tank_TOutput t_output;
	};
} api_clash_Tank;
typedef enum api_clash_Shift_tag {
	API_CLASH_SHIFT_UP = 0,
	API_CLASH_SHIFT_DOWN = 1,
	API_CLASH_SHIFT_TAG = 2,
} api_clash_Shift_tag;
typedef struct api_clash_Shift_Up {
	uint8_t _0;
} api_clash_Shift_Up;
typedef struct api_clash_Shift_Tag {
	uint8_t _0;
} api_clash_Shift_Tag;
typedef struct api_clash_Shift_ {
	api_clash_Shift_tag tag;
	union {
		api_clash_Shift_Up up;
		api_clash_Shift_Tag tag_;
	};
} api_clash_Shift_;
typedef struct api_Log_vtable {
	void (*free)(void *data);
	bool (*log)(void *data, uint8_t level, std_buf line);
} api_Log_vtable;
typedef struct api_Log {
	const api_Log_vtable *vtable;
	void *data;
} api_Log;
typedef struct api_Sensor_vtable {
	void (*free)(void *data);
	uint32_t (*read)(void *data);
	uint8_t (*interface)(void *data);
	void (*close)(void *data);
} api_Sensor_vtable;
typedef struct api_Sensor {
	const api_Sensor_vtable *vtable;
	void *data;
} api_Sensor;
typedef struct api_Scan_vtable {
	void (*free)(void *data);
	uint64_t (*scan)(void *data, std_buf payload, std_buf rest);
} api_Scan_vtable;
typedef struct api_Scan {
	const api_Scan_vtable *vtable;
	void *data;
} api_Scan;
typedef struct api_Beat_vtable {
	void (*free)(void *data);
	uint32_t (*beat)(void *data);
} api_Beat_vtable;
typedef struct api_Beat {
	const api_Beat_vtable *vtable;
	void *data;
} api_Beat;
typedef struct api_Turner_vtable {
	void (*free)(void *data);
	uint64_t (*by)(void *data);
	uint64_t (*once)(void *data);
} api_Turner_vtable;
typedef struct api_Turner {
	const api_Turner_vtable *vtable;
	void *data;
} api_Turner;
typedef struct api_Undo_vtable {
	void (*free)(void *data);
	uint32_t (*delete_)(void *data, uint32_t n);
	uint32_t (*free_)(void *data);
	uint8_t (*type_)(void *data);
} api_Undo_vtable;
typedef struct api_Undo {
	const api_Undo_vtable *vtable;
	void *data;
} api_Undo;
typedef struct api_Stretch_vtable {
	void (*free)(void *data);
	size_t (*stretch)(void *data);
} api_Stretch_vtable;
typedef struct api_Stretch {
	const api_Stretch_vtable *vtable;
	void *data;
} api_Stretch;
typedef struct api_clash_Source_vtable {
	void (*free)(void *data);
	void (*wait)(void *data);
	uint8_t (*read_byte)(void *data);
} api_clash_Source_vtable;
typedef struct api_clash_Source {
	const api_clash_Source_vtable *vtable;
	void *data;
} api_clash_Source;
typedef struct api_clash_Eraser_vtable {
	void (*free)(void *data);
	uint8_t (*delete_2)(void *data, uint8_t new_2, uint8_t new_);
	uint8_t (*delete_)(void *data);
} api_clash_Eraser_vtable;
typedef struct api_clash_Eraser {
	const api_clash_Eraser_vtable *vtable;
	void *data;
} api_clash_Eraser;
typedef struct api_clash_Count_vtable {
	void (*free)(void *data);
	uint32_t (*next)(void *data);
} api_clash_Count_vtable;
typedef struct api_clash_Count_ {
	const api_clash_Count_vtable *vtable;
	void *data;
} api_clash_Count_;
typedef struct api_ByteFields_ref { std_ref raw; } api_ByteFields_ref;
API_MUST_USE api_ByteFields_ref api_ByteFields_as_ref(api_ByteFields value);
API_MUST_USE api_ByteFields api_ByteFields_clone_ref(api_ByteFields_ref value, std_status *status);
typedef struct api_ByteFields_mut { api_ByteFields_ref shared; } api_ByteFields_mut;
API_MUST_USE api_ByteFields_mut api_ByteFields_as_mut(api_ByteFields value);
void api_ByteFields_ref_free(api_ByteFields_ref value);
typedef struct api_Clash_ref { std_ref raw; } api_Clash_ref;
API_MUST_USE api_Clash_ref api_Clash_as_ref(api_Clash value);
API_MUST_USE api_Clash api_Clash_clone_ref(api_Clash_ref value, std_status *status);
typedef struct api_Clash_mut { api_Clash_ref shared; } api_Clash_mut;
API_MUST_USE api_Clash_mut api_Clash_as_mut(api_Clash value);
void api_Clash_ref_free(api_Clash_ref value);
typedef struct api_Event_ref { std_ref raw; } api_Event_ref;
API_MUST_USE api_Event_ref api_Event_as_ref(api_Event value);
API_MUST_USE api_Event api_Event_clone_ref(api_Event_ref value, std_status *status);
typedef struct api_Event_mut { api_Event_ref shared; } api_Event_mut;
API_MUST_USE api_Event_mut api_Event_as_mut(api_Event value);
void api_Event_ref_free(api_Event_ref value);
typedef struct api_Extent_ref { std_ref raw; } api_Extent_ref;
API_MUST_USE api_Extent_ref api_Extent_as_ref(api_Extent value);
API_MUST_USE api_Extent api_Extent_clone_ref(api_Extent_ref value, std_status *status);
typedef struct api_Extent_mut { api_Extent_ref shared; } api_Extent_mut;
API_MUST_USE api_Extent_mut api_Extent_as_mut(api_Extent value);
API_MUST_USE api_Extent api_Extent_ref_take(api_Extent_mut value, std_status *status);
void api_Extent_ref_free(api_Extent_ref value);
typedef struct api_Hits_ref { std_ref raw; } api_Hits_ref;
API_MUST_USE api_Hits_ref api_Hits_as_ref(api_Hits value);
API_MUST_USE api_Hits api_Hits_clone_ref(api_Hits_ref value, std_status *status);
typedef struct api_Hits_mut { api_Hits_ref shared; } api_Hits_mut;
API_MUST_USE api_Hits_mut api_Hits_as_mut(api_Hits value);
API_MUST_USE api_Hits api_Hits_ref_take(api_Hits_mut value, std_status *status);
void api_Hits_ref_free(api_Hits_ref value);
typedef struct api_Label_ref { std_ref raw; } api_Label_ref;
API_MUST_USE api_Label_ref api_Label_as_ref(api_Label value);
API_MUST_USE api_Label api_Label_clone_ref(api_Label_ref value, std_status *status);
typedef struct api_Label_mut { api_Label_ref shared; } api_Label_mut;
API_MUST_USE api_Label_mut api_Label_as_mut(api_Label value);
void api_Label_ref_free(api_Label_ref value);
typedef struct api_Lamp_ref { std_ref raw; } api_Lamp_ref;
API_MUST_USE api_Lamp_ref api_Lamp_as_ref(api_Lamp value);
API_MUST_USE api_Lamp api_Lamp_clone_ref(api_Lamp_ref value, std_status *status);
typedef struct api_Lamp_mut { api_Lamp_ref shared; } api_Lamp_mut;
API_MUST_USE api_Lamp_mut api_Lamp_as_mut(api_Lamp value);
API_MUST_USE api_Lamp api_Lamp_ref_take(api_Lamp_mut value, std_status *status);
void api_Lamp_ref_free(api_Lamp_ref value);
typedef struct api_Packet_ref { std_ref raw; } api_Packet_ref;
API_MUST_USE api_Packet_ref api_Packet_as_ref(api_Packet value);
API_MUST_USE api_Packet api_Packet_clone_ref(api_Packet_ref value, std_status *status);
typedef struct api_Packet_mut { api_Packet_ref shared; } api_Packet_mut;
API_MUST_USE api_Packet_mut api_Packet_as_mut(api_Packet value);
API_MUST_USE api_Packet api_Packet_ref_take(api_Packet_mut value, std_status *status);
void api_Packet_ref_free(api_Packet_ref value);
typedef struct api_Parcel_ref { std_ref raw; } api_Parcel_ref;
API_MUST_USE api_Parcel_ref api_Parcel_into_ref(api_Parcel value, std_status *status);
typedef struct api_Parcel_mut { api_Parcel_ref shared; } api_Parcel_mut;
API_MUST_USE api_Parcel_mut api_Parcel_into_mut(api_Parcel value, std_status *status);
API_MUST_USE api_Parcel_ref api_Parcel_copy_ref(api_Parcel value, std_status *status);
API_MUST_USE api_Parcel_mut api_Parcel_copy_mut(api_Parcel value, std_status *status);
void api_Parcel_ref_free(api_Parcel_ref value);
typedef struct api_Peer_ref { std_ref raw; } api_Peer_ref;
API_MUST_USE api_Peer_ref api_Peer_as_ref(api_Peer value);
API_MUST_USE api_Peer api_Peer_clone_ref(api_Peer_ref value, std_status *status);
typedef struct api_Peer_mut { api_Peer_ref shared; } api_Peer_mut;
API_MUST_USE api_Peer_mut api_Peer_as_mut(api_Peer value);
void api_Peer_ref_free(api_Peer_ref value);
typedef struct api_Point_ref { std_ref raw; } api_Point_ref;
API_MUST_USE api_Point_ref api_Point_as_ref(api_Point value);
API_MUST_USE api_Point api_Point_clone_ref(api_Point_ref value, std_status *status);
typedef struct api_Point_mut { api_Point_ref shared; } api_Point_mut;
API_MUST_USE api_Point_mut api_Point_as_mut(api_Point value);
void api_Point_ref_free(api_Point_ref value);
typedef struct api_Reading_ref { std_ref raw; } api_Reading_ref;
API_MUST_USE api_Reading_ref api_Reading_as_ref(api_Reading value);
API_MUST_USE api_Reading api_Reading_clone_ref(api_Reading_ref value, std_status *status);
typedef struct api_Reading_mut { api_Reading_ref shared; } api_Reading_mut;
API_MUST_USE api_Reading_mut api_Reading_as_mut(api_Reading value);
void api_Reading_ref_free(api_Reading_ref value);
typedef struct api_Regs_ref { std_ref raw; } api_Regs_ref;
API_MUST_USE api_Regs_ref api_Regs_as_ref(api_Regs value);
API_MUST_USE api_Regs api_Regs_clone_ref(api_Regs_ref value, std_status *status);
typedef struct api_Regs_mut { api_Regs_ref shared; } api_Regs_mut;
API_MUST_USE api_Regs_mut api_Regs_as_mut(api_Regs value);
API_MUST_USE api_Regs api_Regs_ref_take(api_Regs_mut value, std_status *status);
void api_Regs_ref_free(api_Regs_ref value);
typedef struct api_Score_ref { std_ref raw; } api_Score_ref;
API_MUST_USE api_Score_ref api_Score_as_ref(api_Score value);
API_MUST_USE api_Score api_Score_clone_ref(api_Score_ref value, std_status *status);
typedef struct api_Score_mut { api_Score_ref shared; } api_Score_mut;
API_MUST_USE api_Score_mut api_Score_as_mut(api_Score value);
API_MUST_USE api_Score api_Score_ref_take(api_Score_mut value, std_status *status);
void api_Score_ref_free(api_Score_ref value);
typedef struct api_Seat_ref { std_ref raw; } api_Seat_ref;
API_MUST_USE api_Seat_ref api_Seat_into_ref(api_Seat value, std_status *status);
API_MUST_USE api_Seat api_Seat_clone_ref(api_Seat_ref value, std_status *status);
typedef struct api_Seat_mut { api_Seat_ref shared; } api_Seat_mut;
API_MUST_USE api_Seat_mut api_Seat_into_mut(api_Seat value, std_status *status);
API_MUST_USE api_Seat_ref api_Seat_copy_ref(api_Seat value, std_status *status);
API_MUST_USE api_Seat_mut api_Seat_copy_mut(api_Seat value, std_status *status);
void api_Seat_ref_free(api_Seat_ref value);
typedef struct api_Span_ref { std_ref raw; } api_Span_ref;
API_MUST_USE api_Span_ref api_Span_as_ref(api_Span value);
API_MUST_USE api_Span api_Span_clone_ref(api_Span_ref value, std_status *status);
typedef struct api_Span_mut { api_Span_ref shared; } api_Span_mut;
API_MUST_USE api_Span_mut api_Span_as_mut(api_Span value);
void api_Span_ref_free(api_Span_ref value);
typedef struct api_Stamped_ref { std_ref raw; } api_Stamped_ref;
API_MUST_USE api_Stamped_ref api_Stamped_as_ref(api_Stamped value);
typedef struct api_Stamped_mut { api_Stamped_ref shared; } api_Stamped_mut;
API_MUST_USE api_Stamped_mut api_Stamped_as_mut(api_Stamped value);
void api_Stamped_ref_free(api_Stamped_ref value);
typedef struct api_Walk_ref { std_ref raw; } api_Walk_ref;
API_MUST_USE api_Walk_ref api_Walk_as_ref(api_Walk value);
API_MUST_USE api_Walk api_Walk_clone_ref(api_Walk_ref value, std_status *status);
typedef struct api_Walk_mut { api_Walk_ref shared; } api_Walk_mut;
API_MUST_USE api_Walk_mut api_Walk_as_mut(api_Walk value);
API_MUST_USE api_Walk api_Walk_ref_take(api_Walk_mut value, std_status *status);
void api_Walk_ref_free(api_Walk_ref value);
typedef struct api_Weighted_ref { std_ref raw; } api_Weighted_ref;
API_MUST_USE api_Weighted_ref api_Weighted_as_ref(api_Weighted value);
typedef struct api_Weighted_mut { api_Weighted_ref shared; } api_Weighted_mut;
API_MUST_USE api_Weighted_mut api_Weighted_as_mut(api_Weighted value);
void api_Weighted_ref_free(api_Weighted_ref value);
typedef struct api_Window_ref { std_ref raw; } api_Window_ref;
API_MUST_USE api_Window_ref api_Window_as_ref(api_Window value);
API_MUST_USE api_Window api_Window_clone_ref(api_Window_ref value, std_status *status);
typedef struct api_Window_mut { api_Window_ref shared; } api_Window_mut;
API_MUST_USE api_Window_mut api_Window_as_mut(api_Window value);
void api_Window_ref_free(api_Window_ref value);
typedef struct api_Word_ref { std_ref raw; } api_Word_ref;
API_MUST_USE api_Word_ref api_Word_as_ref(api_Word value);
API_MUST_USE api_Word api_Word_clone_ref(api_Word_ref value, std_status *status);
typedef struct api_Word_mut { api_Word_ref shared; } api_Word_mut;
API_MUST_USE api_Word_mut api_Word_as_mut(api_Word value);
void api_Word_ref_free(api_Word_ref value);
typedef struct api_array_u8_3_ref { std_ref raw; } api_array_u8_3_ref;
API_MUST_USE api_array_u8_3_ref api_array_u8_3_as_ref(api_array_u8_3 value);
API_MUST_USE api_array_u8_3 api_array_u8_3_clone_ref(api_array_u8_3_ref value, std_status *status);
typedef struct api_array_u8_3_mut { api_array_u8_3_ref shared; } api_array_u8_3_mut;
API_MUST_USE api_array_u8_3_mut api_array_u8_3_as_mut(api_array_u8_3 value);
void api_array_u8_3_ref_free(api_array_u8_3_ref value);
typedef struct api_bytes_ref { std_ref raw; } api_bytes_ref;
API_MUST_USE api_bytes_ref api_bytes_as_ref(std_buf value);
API_MUST_USE std_buf api_bytes_clone_ref(api_bytes_ref value, std_status *status);
void api_bytes_ref_free(api_bytes_ref value);
typedef struct api_hash_set_PathEntry_ref { std_ref raw; } api_hash_set_PathEntry_ref;
API_MUST_USE api_hash_set_PathEntry_ref api_hash_set_PathEntry_as_ref(api_vec_PathEntry value);
void api_hash_set_PathEntry_ref_free(api_hash_set_PathEntry_ref value);
typedef struct api_option_Reading_ref { std_ref raw; } api_option_Reading_ref;
API_MUST_USE api_option_Reading_ref api_option_Reading_as_ref(api_option_Reading value);
API_MUST_USE api_option_Reading api_option_Reading_clone_ref(api_option_Reading_ref value, std_status *status);
typedef struct api_option_Reading_mut { api_option_Reading_ref shared; } api_option_Reading_mut;
API_MUST_USE api_option_Reading_mut api_option_Reading_as_mut(api_option_Reading value);
void api_option_Reading_ref_free(api_option_Reading_ref value);
typedef struct api_set_Rung_ref { std_ref raw; } api_set_Rung_ref;
API_MUST_USE api_set_Rung_ref api_set_Rung_as_ref(api_vec_Rung value);
API_MUST_USE api_vec_Rung api_set_Rung_clone_ref(api_set_Rung_ref value, std_status *status);
void api_set_Rung_ref_free(api_set_Rung_ref value);
typedef struct api_slice_ByteFields_ref { std_ref raw; } api_slice_ByteFields_ref;
API_MUST_USE api_slice_ByteFields_ref api_slice_ByteFields_as_ref(api_vec_ByteFields value);
API_MUST_USE api_vec_ByteFields api_slice_ByteFields_clone_ref(api_slice_ByteFields_ref value, std_status *status);
void api_slice_ByteFields_ref_free(api_slice_ByteFields_ref value);
typedef struct api_slice_Fudged_ref { std_ref raw; } api_slice_Fudged_ref;
API_MUST_USE api_slice_Fudged_ref api_slice_Fudged_into_ref(api_vec_Fudged value, std_status *status);
API_MUST_USE api_vec_Fudged api_slice_Fudged_clone_ref(api_slice_Fudged_ref value, std_status *status);
void api_slice_Fudged_ref_free(api_slice_Fudged_ref value);
typedef struct api_slice_Label_ref { std_ref raw; } api_slice_Label_ref;
API_MUST_USE api_slice_Label_ref api_slice_Label_as_ref(api_vec_Label value);
API_MUST_USE api_vec_Label api_slice_Label_clone_ref(api_slice_Label_ref value, std_status *status);
void api_slice_Label_ref_free(api_slice_Label_ref value);
typedef struct api_slice_Point_ref { std_ref raw; } api_slice_Point_ref;
API_MUST_USE api_slice_Point_ref api_slice_Point_as_ref(api_vec_Point value);
API_MUST_USE api_vec_Point api_slice_Point_clone_ref(api_slice_Point_ref value, std_status *status);
void api_slice_Point_ref_free(api_slice_Point_ref value);
typedef struct api_slice_Seat_ref { std_ref raw; } api_slice_Seat_ref;
API_MUST_USE api_slice_Seat_ref api_slice_Seat_into_ref(api_vec_Seat value, std_status *status);
API_MUST_USE api_vec_Seat api_slice_Seat_clone_ref(api_slice_Seat_ref value, std_status *status);
void api_slice_Seat_ref_free(api_slice_Seat_ref value);
typedef struct api_slice_Ticket_ref { std_ref raw; } api_slice_Ticket_ref;
API_MUST_USE api_slice_Ticket_ref api_slice_Ticket_as_ref(api_vec_Ticket value);
API_MUST_USE api_vec_Ticket api_slice_Ticket_clone_ref(api_slice_Ticket_ref value, std_status *status);
void api_slice_Ticket_ref_free(api_slice_Ticket_ref value);
typedef struct api_slice_bytes_ref { std_ref raw; } api_slice_bytes_ref;
API_MUST_USE api_slice_bytes_ref api_slice_bytes_as_ref(api_vec_bytes value);
API_MUST_USE api_vec_bytes api_slice_bytes_clone_ref(api_slice_bytes_ref value, std_status *status);
void api_slice_bytes_ref_free(api_slice_bytes_ref value);
typedef struct api_slice_i64_ref { std_ref raw; } api_slice_i64_ref;
API_MUST_USE api_slice_i64_ref api_slice_i64_as_ref(api_vec_i64 value);
API_MUST_USE api_vec_i64 api_slice_i64_clone_ref(api_slice_i64_ref value, std_status *status);
void api_slice_i64_ref_free(api_slice_i64_ref value);
typedef struct api_slice_string_ref { std_ref raw; } api_slice_string_ref;
API_MUST_USE api_slice_string_ref api_slice_string_as_ref(api_vec_string value);
API_MUST_USE api_vec_string api_slice_string_clone_ref(api_slice_string_ref value, std_status *status);
void api_slice_string_ref_free(api_slice_string_ref value);
typedef struct api_slice_u32_ref { std_ref raw; } api_slice_u32_ref;
API_MUST_USE api_slice_u32_ref api_slice_u32_as_ref(api_vec_u32 value);
API_MUST_USE api_vec_u32 api_slice_u32_clone_ref(api_slice_u32_ref value, std_status *status);
void api_slice_u32_ref_free(api_slice_u32_ref value);
typedef struct api_string_ref { std_ref raw; } api_string_ref;
API_MUST_USE api_string_ref api_string_as_ref(std_buf value);
API_MUST_USE std_buf api_string_clone_ref(api_string_ref value, std_status *status);
void api_string_ref_free(api_string_ref value);
typedef struct api_tuple_vec_u8_ref { std_ref raw; } api_tuple_vec_u8_ref;
API_MUST_USE api_tuple_vec_u8_ref api_tuple_vec_u8_as_ref(api_tuple_bytes value);
API_MUST_USE api_tuple_bytes api_tuple_vec_u8_clone_ref(api_tuple_vec_u8_ref value, std_status *status);
typedef struct api_tuple_vec_u8_mut { api_tuple_vec_u8_ref shared; } api_tuple_vec_u8_mut;
API_MUST_USE api_tuple_vec_u8_mut api_tuple_vec_u8_as_mut(api_tuple_bytes value);
void api_tuple_vec_u8_ref_free(api_tuple_vec_u8_ref value);
typedef struct api_tuple_vec_u8_u32_ref { std_ref raw; } api_tuple_vec_u8_u32_ref;
API_MUST_USE api_tuple_vec_u8_u32_ref api_tuple_vec_u8_u32_as_ref(api_tuple_bytes_u32 value);
API_MUST_USE api_tuple_bytes_u32 api_tuple_vec_u8_u32_clone_ref(api_tuple_vec_u8_u32_ref value, std_status *status);
typedef struct api_tuple_vec_u8_u32_mut { api_tuple_vec_u8_u32_ref shared; } api_tuple_vec_u8_u32_mut;
API_MUST_USE api_tuple_vec_u8_u32_mut api_tuple_vec_u8_u32_as_mut(api_tuple_bytes_u32 value);
void api_tuple_vec_u8_u32_ref_free(api_tuple_vec_u8_u32_ref value);
typedef struct api_u32_ref { std_ref raw; } api_u32_ref;
API_MUST_USE api_u32_ref api_u32_as_ref(uint32_t value);
API_MUST_USE uint32_t api_u32_clone_ref(api_u32_ref value, std_status *status);
typedef struct api_u32_mut { api_u32_ref shared; } api_u32_mut;
API_MUST_USE api_u32_mut api_u32_as_mut(uint32_t value);
void api_u32_ref_free(api_u32_ref value);
typedef struct api_vec_Point_ref { std_ref raw; } api_vec_Point_ref;
API_MUST_USE api_vec_Point_ref api_vec_Point_as_ref(api_vec_Point value);
API_MUST_USE api_vec_Point api_vec_Point_clone_ref(api_vec_Point_ref value, std_status *status);
void api_vec_Point_ref_free(api_vec_Point_ref value);
typedef struct api_vec_u8_ref { std_ref raw; } api_vec_u8_ref;
API_MUST_USE api_vec_u8_ref api_vec_u8_as_ref(std_buf value);
API_MUST_USE std_buf api_vec_u8_clone_ref(api_vec_u8_ref value, std_status *status);
void api_vec_u8_ref_free(api_vec_u8_ref value);
typedef struct api_ByteFields_arg {
	bool is_view;
	union {
		api_ByteFields view;
		api_ByteFields_ref loan;
	};
} api_ByteFields_arg;
typedef struct api_Label_arg {
	bool is_view;
	union {
		api_Label view;
		api_Label_ref loan;
	};
} api_Label_arg;
typedef struct api_Span_arg {
	bool is_view;
	union {
		api_Span view;
		api_Span_ref loan;
	};
} api_Span_arg;
typedef struct api_bytes_arg {
	bool is_view;
	union {
		std_buf view;
		std_bytes_ref loan;
	};
} api_bytes_arg;
typedef struct api_slice_ByteFields_arg {
	bool is_view;
	union {
		api_vec_ByteFields view;
		api_slice_ByteFields_ref loan;
	};
} api_slice_ByteFields_arg;
typedef struct api_slice_Point_arg {
	bool is_view;
	union {
		api_vec_Point view;
		api_slice_Point_ref loan;
	};
} api_slice_Point_arg;
typedef struct api_slice_bytes_arg {
	bool is_view;
	union {
		api_vec_bytes view;
		api_slice_bytes_ref loan;
	};
} api_slice_bytes_arg;
typedef struct api_slice_i64_arg {
	bool is_view;
	union {
		api_vec_i64 view;
		api_slice_i64_ref loan;
	};
} api_slice_i64_arg;
typedef struct api_slice_string_arg {
	bool is_view;
	union {
		api_vec_string view;
		api_slice_string_ref loan;
	};
} api_slice_string_arg;
typedef struct api_slice_u32_arg {
	bool is_view;
	union {
		api_vec_u32 view;
		api_slice_u32_ref loan;
	};
} api_slice_u32_arg;
typedef struct api_str_arg {
	bool is_view;
	union {
		std_buf view;
		std_str_ref loan;
	};
} api_str_arg;
typedef struct api_Counter_slot api_Counter_slot;
typedef struct api_Counter_future {
	bool (*poll)(void *data, std_waker waker, api_Counter_slot *slot);
	void (*free)(void *data);
	void *data;
} api_Counter_future;
void api_Counter_slot_set(api_Counter_slot *slot, api_Counter *value, std_status *status);
typedef struct api_Label_slot api_Label_slot;
typedef struct api_Label_future {
	bool (*poll)(void *data, std_waker waker, api_Label_slot *slot);
	void (*free)(void *data);
	void *data;
} api_Label_future;
void api_Label_slot_set(api_Label_slot *slot, api_Label value);
typedef struct api_Needle_f32_slot api_Needle_f32_slot;
typedef struct api_Needle_f32_future {
	bool (*poll)(void *data, std_waker waker, api_Needle_f32_slot *slot);
	void (*free)(void *data);
	void *data;
} api_Needle_f32_future;
void api_Needle_f32_slot_set(api_Needle_f32_slot *slot, api_Needle_f32 value);
typedef struct api_Packet_slot api_Packet_slot;
typedef struct api_Packet_future {
	bool (*poll)(void *data, std_waker waker, api_Packet_slot *slot);
	void (*free)(void *data);
	void *data;
} api_Packet_future;
void api_Packet_slot_set(api_Packet_slot *slot, api_Packet value);
typedef struct api_Parcel_slot api_Parcel_slot;
void api_Parcel_slot_set(api_Parcel_slot *slot, api_Parcel value, std_status *status);
typedef struct api_box_range_u32_slot api_box_range_u32_slot;
typedef struct api_box_range_u32_future {
	bool (*poll)(void *data, std_waker waker, api_box_range_u32_slot *slot);
	void (*free)(void *data);
	void *data;
} api_box_range_u32_future;
void api_box_range_u32_slot_set(api_box_range_u32_slot *slot, api_range_u32 value);
typedef struct api_bytes_slot api_bytes_slot;
typedef struct api_bytes_future {
	bool (*poll)(void *data, std_waker waker, api_bytes_slot *slot);
	void (*free)(void *data);
	void *data;
} api_bytes_future;
void api_bytes_slot_set(api_bytes_slot *slot, std_buf value);
typedef struct api_result_Point_Error_slot api_result_Point_Error_slot;
typedef struct api_result_Point_Error_future {
	bool (*poll)(void *data, std_waker waker, api_result_Point_Error_slot *slot);
	void (*free)(void *data);
	void *data;
} api_result_Point_Error_future;
void api_result_Point_Error_slot_set(api_result_Point_Error_slot *slot, api_Point value);
void api_result_Point_Error_slot_fail(api_result_Point_Error_slot *slot, api_Error error);
typedef struct api_result_option_PacketBatch_string_slot api_result_option_PacketBatch_string_slot;
void api_result_option_PacketBatch_string_slot_set(api_result_option_PacketBatch_string_slot *slot, api_option_PacketBatch value);
void api_result_option_PacketBatch_string_slot_fail(api_result_option_PacketBatch_string_slot *slot, std_buf error);
typedef struct api_result_unit_Error_slot api_result_unit_Error_slot;
typedef struct api_result_unit_Error_future {
	bool (*poll)(void *data, std_waker waker, api_result_unit_Error_slot *slot);
	void (*free)(void *data);
	void *data;
} api_result_unit_Error_future;
void api_result_unit_Error_slot_set(api_result_unit_Error_slot *slot);
void api_result_unit_Error_slot_fail(api_result_unit_Error_slot *slot, api_Error error);
typedef struct api_string_slot api_string_slot;
typedef struct api_string_future {
	bool (*poll)(void *data, std_waker waker, api_string_slot *slot);
	void (*free)(void *data);
	void *data;
} api_string_future;
void api_string_slot_set(api_string_slot *slot, std_buf value);
typedef struct api_u32_slot api_u32_slot;
typedef struct api_u32_future {
	bool (*poll)(void *data, std_waker waker, api_u32_slot *slot);
	void (*free)(void *data);
	void *data;
} api_u32_future;
void api_u32_slot_set(api_u32_slot *slot, uint32_t value);
typedef struct api_vec_u8_slot api_vec_u8_slot;
typedef struct api_vec_u8_future {
	bool (*poll)(void *data, std_waker waker, api_vec_u8_slot *slot);
	void (*free)(void *data);
	void *data;
} api_vec_u8_future;
void api_vec_u8_slot_set(api_vec_u8_slot *slot, std_buf value);
#endif
#ifndef API_H_CRATE_API
#define API_H_CRATE_API
#ifdef __cplusplus
extern "C" {
#endif
#define API_LIMIT ((uint64_t)1000ULL)
#define API_FAR ((int64_t)9223372036854775807LL)
#if UINTPTR_MAX == 0xFFFFFFFFu
#define API_WASM_PAGE ((uint32_t)65536U)
#endif
#define API_EOF ((int32_t)-1)
#define API_URL ((uint64_t)1000ULL)
#define API_STEP ((uint64_t)1ULL)
#if UINTPTR_MAX == 0xFFFFFFFFFFFFFFFFu
#define API_WORD ((size_t)18446744073709551615ULL)
#endif
void api_Parcel_free(api_Parcel *self);
void api_Needle_f32_free(api_Needle_f32 *self);
void api_Weighted_free(api_Weighted *self);
uint64_t api_Weighted_total(const api_Weighted *self);
uint64_t api_Weighted_total_ref(api_Weighted_ref self, std_status *status);
void api_Stamped_free(api_Stamped *self);
uint64_t api_Stamped_total(const api_Stamped *self);
uint64_t api_Stamped_total_ref(api_Stamped_ref self, std_status *status);
void api_CancellationError_free(api_CancellationError *self);
void api_PacketBatch_free(api_PacketBatch *self);
void api_Hasher_free(api_Hasher *self);
void api_IdKey_free(api_IdKey *self);
bool api_IdKey_eq(const api_IdKey *a, const api_IdKey *b, std_status *status);
uint64_t api_IdKey_hash(const api_IdKey *self, std_status *status);
void api_Point_free(api_Point *self);
bool api_Point_eq(const api_Point *a, const api_Point *b);
API_MUST_USE std_buf api_Point_debug(const api_Point *self);
api_Point api_Point_default(void);
api_Point api_Point_offset(const api_Point *self, int32_t dx, int32_t dy);
int32_t api_Point_get_x(void);
void api_Label_free(api_Label *self);
bool api_Label_eq(const api_Label *a, const api_Label *b);
API_MUST_USE std_buf api_Label_debug(const api_Label *self);
API_MUST_USE bool api_Label_words(const api_Label *self, std_buf *out0, std_buf *out1, std_buf *err);
API_MUST_USE bool api_Label_words_ref(api_Label_ref self, std_str_ref *out0, std_str_ref *out1, api_string_ref *err, std_status *status);
void api_Note_free(api_Note *self);
bool api_Note_eq(const api_Note *a, const api_Note *b);
API_MUST_USE std_buf api_Note_debug(const api_Note *self);
API_MUST_USE api_Note api_Note_default(void);
void api_Reading_free(api_Reading *self);
bool api_Reading_eq(const api_Reading *a, const api_Reading *b);
API_MUST_USE std_buf api_Reading_debug(const api_Reading *self);
API_MUST_USE api_option_Reading api_Reading_next(const api_Reading *self);
API_MUST_USE api_option_Reading api_Reading_next_ref(api_Reading_ref self, std_status *status);
void api_Packaged_free(api_Packaged *self);
bool api_Packaged_eq(const api_Packaged *a, const api_Packaged *b);
API_MUST_USE std_buf api_Packaged_debug(const api_Packaged *self);
api_Point api_Packaged_point(const api_Packaged *self);
api_Shape api_Packaged_shape(const api_Packaged *self);
void api_Atlas_free(api_Atlas *self);
bool api_Atlas_eq(const api_Atlas *a, const api_Atlas *b);
API_MUST_USE std_buf api_Atlas_debug(const api_Atlas *self);
API_MUST_USE api_Atlas api_Atlas_with(const api_Atlas *self, std_buf name, api_Point at);
API_MUST_USE api_Atlas api_Atlas_with_ref(const api_Atlas *self, api_str_arg name, api_Point at, std_status *status);
void api_Span_free(api_Span *self);
bool api_Span_eq(const api_Span *a, const api_Span *b);
API_MUST_USE std_buf api_Span_debug(const api_Span *self);
void api_Window_free(api_Window *self);
bool api_Window_eq(const api_Window *a, const api_Window *b);
API_MUST_USE std_buf api_Window_debug(const api_Window *self);
bool api_Window_contains(const api_Window *self, uint64_t n);
bool api_Window_contains_ref(api_Window_ref self, uint64_t n, std_status *status);
bool api_Ticket_eq(const api_Ticket *a, const api_Ticket *b);
API_MUST_USE std_buf api_Ticket_debug(const api_Ticket *self);
api_Ticket api_Ticket_new(uint32_t number);
uint32_t api_Ticket_number(const api_Ticket *self);
void api_Ticket_wait(const api_Ticket *self);
uint32_t api_Ticket_clones(void);
void api_Seat_free(api_Seat *self);
bool api_Seat_eq(const api_Seat *a, const api_Seat *b, std_status *status);
API_MUST_USE std_buf api_Seat_debug(const api_Seat *self, std_status *status);
uint64_t api_Seat_count(const api_Seat *self, std_status *status);
uint64_t api_Seat_count_ref(api_Seat_ref self, std_status *status);
bool api_Stamp_eq(const api_Stamp *a, const api_Stamp *b);
int8_t api_Stamp_partial_cmp(const api_Stamp *a, const api_Stamp *b);
int8_t api_Stamp_cmp(const api_Stamp *a, const api_Stamp *b);
API_MUST_USE std_buf api_Stamp_debug(const api_Stamp *self);
api_Stamp api_Stamp_default(void);
api_Stamp api_Stamp_from_millis(uint64_t millis);
uint64_t api_Stamp_secs(const api_Stamp *self);
api_Stamp api_Stamp_whole(const api_Stamp *self);
bool api_Stamp_later(const api_Stamp *self, api_Stamp other);
bool api_Moment_eq(const api_Moment *a, const api_Moment *b);
API_MUST_USE std_buf api_Moment_debug(const api_Moment *self);
api_option_Moment api_Moment_new(uint64_t ticks, uint64_t rate);
uint64_t api_Moment_millis(const api_Moment *self);
api_Moment api_Moment_after(const api_Moment *self, uint64_t ticks);
bool api_LongArray_eq(const api_LongArray *a, const api_LongArray *b);
API_MUST_USE std_buf api_LongArray_debug(const api_LongArray *self);
api_LongArray api_LongArray_new(uint64_t low, uint64_t high);
uint64_t api_LongArray_c_(const api_LongArray *self);
void api_LongArray_also(const api_LongArray *self, void (*f)(void *data, uint64_t), void *f_data);
void api_JvmField_free(api_JvmField *self);
bool api_JvmField_eq(const api_JvmField *a, const api_JvmField *b);
API_MUST_USE std_buf api_JvmField_debug(const api_JvmField *self);
void api_JvmStatic_free(api_JvmStatic *self);
bool api_JvmStatic_eq(const api_JvmStatic *a, const api_JvmStatic *b);
API_MUST_USE std_buf api_JvmStatic_debug(const api_JvmStatic *self);
void api_OptIn_free(api_OptIn *self);
bool api_OptIn_eq(const api_OptIn *a, const api_OptIn *b);
API_MUST_USE std_buf api_OptIn_debug(const api_OptIn *self);
bool api_Wide_eq(const api_Wide *a, const api_Wide *b);
API_MUST_USE std_buf api_Wide_debug(const api_Wide *self);
api_Wide api_Wide_new(uint64_t seed);
uint64_t api_Wide_sum(const api_Wide *self);
void api_Clocked_free(api_Clocked *self);
bool api_Clocked_eq(const api_Clocked *a, const api_Clocked *b);
API_MUST_USE std_buf api_Clocked_debug(const api_Clocked *self);
bool api_Rated_eq(const api_Rated *a, const api_Rated *b);
API_MUST_USE std_buf api_Rated_debug(const api_Rated *self);
api_Rated api_Rated_new(uint64_t count, uint64_t scale);
uint64_t api_Rated_scale(const api_Rated *self);
API_MUST_USE std_buf api_Score_debug(const api_Score *self);
api_Score api_Score_of(uint64_t count);
uint64_t api_Score_count(const api_Score *self);
void api_Score_add(api_Score *self, api_Score other);
void api_Score_add_ref(api_Score_mut self, api_Score other, std_status *status);
api_Score api_Score_doubled(const api_Score *self);
uint64_t api_Score_take(api_Score *self);
uint64_t api_Score_take_ref(api_Score_mut self, std_status *status);
uint64_t api_Score_note(api_Score *self, const api_Mark *mark, std_status *status);
uint64_t api_Score_note_ref(api_Score_mut self, const api_Mark *mark, std_status *status);
void api_Score_absorb(api_Score *self, api_Score other, api_Score *other_out, uint64_t *out0, uint64_t *out1);
void api_Score_absorb_ref(api_Score_mut self, api_Score_mut other, uint64_t *out0, uint64_t *out1, std_status *status);
bool api_Hits_eq(const api_Hits *a, const api_Hits *b);
API_MUST_USE std_buf api_Hits_debug(const api_Hits *self);
api_Hits api_Hits_default(void);
uint64_t api_Hits_hits_get(const api_Hits *self);
void api_Hits_hits_set(api_Hits *self, uint64_t value);
void api_Hits_hits_set_ref(api_Hits_mut self, uint64_t value, std_status *status);
uint64_t api_Hits_misses_get(const api_Hits *self);
void api_Hits_misses_set(api_Hits *self, uint64_t value);
void api_Hits_misses_set_ref(api_Hits_mut self, uint64_t value, std_status *status);
api_Hits api_Hits_of(uint64_t hits, uint64_t misses);
void api_Hits_add(api_Hits *self, api_Hits other);
void api_Hits_add_ref(api_Hits_mut self, api_Hits other, std_status *status);
bool api_Hits_eq_(api_Hits *self, api_Hits other);
bool api_Hits_eq_ref(api_Hits_mut self, api_Hits other, std_status *status);
bool api_Regs_eq(const api_Regs *a, const api_Regs *b);
API_MUST_USE std_buf api_Regs_debug(const api_Regs *self);
uint16_t api_Regs_fcw_get(const api_Regs *self);
void api_Regs_fcw_set(api_Regs *self, uint16_t value);
void api_Regs_fcw_set_ref(api_Regs_mut self, uint16_t value, std_status *status);
uint64_t api_Regs_wide_get(const api_Regs *self);
void api_Regs_wide_set(api_Regs *self, uint64_t value);
void api_Regs_wide_set_ref(api_Regs_mut self, uint64_t value, std_status *status);
api_Point api_Regs_at_get(const api_Regs *self);
void api_Regs_at_set(api_Regs *self, api_Point value);
void api_Regs_at_set_ref(api_Regs_mut self, api_Point value, std_status *status);
uint8_t api_Regs_tag_get(const api_Regs *self);
void api_Regs_tag_set(api_Regs *self, uint8_t value);
void api_Regs_tag_set_ref(api_Regs_mut self, uint8_t value, std_status *status);
api_Regs api_Regs_new(uint16_t fcw, uint64_t wide, api_Point at);
uint8_t api_Regs_seed(const api_Regs *self);
bool api_Extent_eq(const api_Extent *a, const api_Extent *b);
API_MUST_USE std_buf api_Extent_debug(const api_Extent *self);
uint64_t api_Extent_start_get(const api_Extent *self);
void api_Extent_start_set(api_Extent *self, uint64_t value);
void api_Extent_start_set_ref(api_Extent_mut self, uint64_t value, std_status *status);
api_Extent api_Extent_new(uint64_t start, uint64_t len);
uint64_t api_Extent_end(const api_Extent *self);
uint64_t api_Extent_slide(api_Extent *self, uint64_t by);
uint64_t api_Extent_slide_ref(api_Extent_mut self, uint64_t by, std_status *status);
void api_Badged_free(api_Badged *self);
bool api_Badged_eq(const api_Badged *a, const api_Badged *b, std_status *status);
API_MUST_USE api_Badged api_Badged_default(void);
API_MUST_USE api_Badged api_Badged_default_homed(void);
bool api_Badged_on_own_thread(const api_Badged *self, std_status *status);
void api_MaybeBadged_free(api_MaybeBadged *self);
API_MUST_USE api_MaybeBadged api_MaybeBadged_default(void);
API_MUST_USE api_MaybeBadged api_MaybeBadged_default_homed(void);
bool api_Loose_eq(const api_Loose *a, const api_Loose *b);
API_MUST_USE std_buf api_Loose_debug(const api_Loose *self);
api_Loose api_Loose_new(uint32_t n, uint32_t tag);
uint32_t api_Loose_tag(const api_Loose *self);
void api_PlainFields_free(api_PlainFields *self);
bool api_PlainFields_eq(const api_PlainFields *a, const api_PlainFields *b);
API_MUST_USE std_buf api_PlainFields_debug(const api_PlainFields *self);
void api_Packet_free(api_Packet *self);
void api_Packet_advance(api_Packet *self);
void api_Packet_advance_ref(api_Packet_mut self, std_status *status);
void api_ByteFields_free(api_ByteFields *self);
void api_Pair_Size_u8_free(api_Pair_Size_u8 *self);
bool api_Pair_Size_u8_eq(const api_Pair_Size_u8 *a, const api_Pair_Size_u8 *b);
API_MUST_USE std_buf api_Pair_Size_u8_debug(const api_Pair_Size_u8 *self);
api_Pair_u8_Size api_Pair_Size_u8_swap(const api_Pair_Size_u8 *self);
void api_Pair_non_zero_u16_free(api_Pair_non_zero_u16 *self);
bool api_Pair_non_zero_u16_eq(const api_Pair_non_zero_u16 *a, const api_Pair_non_zero_u16 *b);
API_MUST_USE std_buf api_Pair_non_zero_u16_debug(const api_Pair_non_zero_u16 *self);
api_Pair_non_zero_u16 api_Pair_non_zero_u16_swap(const api_Pair_non_zero_u16 *self);
bool api_Pair_non_zero_u16_even(const api_Pair_non_zero_u16 *self);
void api_Pair_u32_free(api_Pair_u32 *self);
bool api_Pair_u32_eq(const api_Pair_u32 *a, const api_Pair_u32 *b);
API_MUST_USE std_buf api_Pair_u32_debug(const api_Pair_u32 *self);
api_Pair_u32 api_Pair_u32_swap(const api_Pair_u32 *self);
bool api_Pair_u32_even(const api_Pair_u32 *self);
uint32_t api_Pair_u32_sum(const api_Pair_u32 *self);
api_Pair_u8_Size api_Pair_u32_beside_Size(const api_Pair_u32 *self, api_Size right);
void api_Pair_u8_Size_free(api_Pair_u8_Size *self);
bool api_Pair_u8_Size_eq(const api_Pair_u8_Size *a, const api_Pair_u8_Size *b);
API_MUST_USE std_buf api_Pair_u8_Size_debug(const api_Pair_u8_Size *self);
api_Pair_Size_u8 api_Pair_u8_Size_swap(const api_Pair_u8_Size *self);
void api_Left_Right_u8_free(api_Left_Right_u8 *self);
bool api_Left_Right_u8_eq(const api_Left_Right_u8 *a, const api_Left_Right_u8 *b);
API_MUST_USE std_buf api_Left_Right_u8_debug(const api_Left_Right_u8 *self);
void api_Left_u8_free(api_Left_u8 *self);
bool api_Left_u8_eq(const api_Left_u8 *a, const api_Left_u8 *b);
API_MUST_USE std_buf api_Left_u8_debug(const api_Left_u8 *self);
void api_Right_Left_u8_free(api_Right_Left_u8 *self);
bool api_Right_Left_u8_eq(const api_Right_Left_u8 *a, const api_Right_Left_u8 *b);
API_MUST_USE std_buf api_Right_Left_u8_debug(const api_Right_Left_u8 *self);
void api_Right_u8_free(api_Right_u8 *self);
bool api_Right_u8_eq(const api_Right_u8 *a, const api_Right_u8 *b);
API_MUST_USE std_buf api_Right_u8_debug(const api_Right_u8 *self);
void api_Inner_u8_free(api_Inner_u8 *self);
bool api_Inner_u8_eq(const api_Inner_u8 *a, const api_Inner_u8 *b);
API_MUST_USE std_buf api_Inner_u8_debug(const api_Inner_u8 *self);
void api_Boxed_u16_free(api_Boxed_u16 *self);
bool api_Boxed_u16_eq(const api_Boxed_u16 *a, const api_Boxed_u16 *b);
API_MUST_USE std_buf api_Boxed_u16_debug(const api_Boxed_u16 *self);
void api_Boxed_u8_free(api_Boxed_u8 *self);
bool api_Boxed_u8_eq(const api_Boxed_u8 *a, const api_Boxed_u8 *b);
API_MUST_USE std_buf api_Boxed_u8_debug(const api_Boxed_u8 *self);
void api_LogCount_free(api_LogCount *self);
bool api_LogCount_eq(const api_LogCount *a, const api_LogCount *b);
API_MUST_USE std_buf api_LogCount_debug(const api_LogCount *self);
void api_Wrap_u32_free(api_Wrap_u32 *self);
bool api_Wrap_u32_eq(const api_Wrap_u32 *a, const api_Wrap_u32 *b);
API_MUST_USE std_buf api_Wrap_u32_debug(const api_Wrap_u32 *self);
void api_PolarTurn_free(api_PolarTurn *self);
bool api_PolarTurn_eq(const api_PolarTurn *a, const api_PolarTurn *b);
API_MUST_USE std_buf api_PolarTurn_debug(const api_PolarTurn *self);
void api_Peer_free(api_Peer *self);
bool api_Peer_eq(const api_Peer *a, const api_Peer *b);
API_MUST_USE std_buf api_Peer_debug(const api_Peer *self);
API_MUST_USE api_vec_string api_Peer_aliases(const api_Peer *self);
API_MUST_USE api_vec_string api_Peer_aliases_ref(api_Peer_ref self, std_status *status);
API_MUST_USE api_Peer api_Peer_next(const api_Peer *self, std_buf name);
API_MUST_USE api_Peer api_Peer_next_ref(api_Peer_ref self, api_str_arg name, std_status *status);
void api_Shadowed_free(api_Shadowed *self);
bool api_Shadowed_eq(const api_Shadowed *a, const api_Shadowed *b);
API_MUST_USE std_buf api_Shadowed_debug(const api_Shadowed *self);
void api_Numbers_free(api_Numbers *self);
bool api_Numbers_eq(const api_Numbers *a, const api_Numbers *b);
API_MUST_USE std_buf api_Numbers_debug(const api_Numbers *self);
API_MUST_USE api_Numbers api_Numbers_edges(void);
API_MUST_USE api_Numbers api_Numbers_zero(bool negative);
API_MUST_USE api_Numbers api_Numbers_reversed(const api_Numbers *self);
void api_Measure_free(api_Measure *self);
bool api_Measure_eq(const api_Measure *a, const api_Measure *b);
API_MUST_USE std_buf api_Measure_debug(const api_Measure *self);
API_MUST_USE api_Measure api_Measure_new(double value, bool negative);
void api_Limits_bytes_free(api_Limits_bytes *self);
bool api_Limits_bytes_eq(const api_Limits_bytes *a, const api_Limits_bytes *b);
API_MUST_USE std_buf api_Limits_bytes_debug(const api_Limits_bytes *self);
void api_Limits_duration_free(api_Limits_duration *self);
bool api_Limits_duration_eq(const api_Limits_duration *a, const api_Limits_duration *b);
API_MUST_USE std_buf api_Limits_duration_debug(const api_Limits_duration *self);
void api_Page_free(api_Page *self);
bool api_Page_eq(const api_Page *a, const api_Page *b);
API_MUST_USE std_buf api_Page_debug(const api_Page *self);
api_Page api_Page_default(void);
void api_Booth_free(api_Booth *self);
bool api_Booth_eq(const api_Booth *a, const api_Booth *b, std_status *status);
API_MUST_USE std_buf api_Booth_debug(const api_Booth *self, std_status *status);
void api_Cancelled_free(api_Cancelled *self);
bool api_Cancelled_eq(const api_Cancelled *a, const api_Cancelled *b);
API_MUST_USE std_buf api_Cancelled_debug(const api_Cancelled *self);
void api_StartSeekable_free(api_StartSeekable *self);
bool api_StartSeekable_eq(const api_StartSeekable *a, const api_StartSeekable *b);
API_MUST_USE std_buf api_StartSeekable_debug(const api_StartSeekable *self);
void api_DoubleArray_free(api_DoubleArray *self);
bool api_DoubleArray_eq(const api_DoubleArray *a, const api_DoubleArray *b);
API_MUST_USE std_buf api_DoubleArray_debug(const api_DoubleArray *self);
void api_NonZeros_free(api_NonZeros *self);
API_MUST_USE std_buf api_NonZeros_debug(const api_NonZeros *self);
void api_a_free(api_a *self);
bool api_a_eq(const api_a *a, const api_a *b);
API_MUST_USE std_buf api_a_debug(const api_a *self);
void api_Qualifiers_free(api_Qualifiers *self);
bool api_Qualifiers_eq(const api_Qualifiers *a, const api_Qualifiers *b);
void api_Version_free(api_Version *self);
bool api_Version_eq(const api_Version *a, const api_Version *b);
int8_t api_Version_partial_cmp(const api_Version *a, const api_Version *b);
int8_t api_Version_cmp(const api_Version *a, const api_Version *b);
API_MUST_USE std_buf api_Version_debug(const api_Version *self);
void api_Spot_free(api_Spot *self);
bool api_Spot_eq(const api_Spot *a, const api_Spot *b);
API_MUST_USE std_buf api_Spot_debug(const api_Spot *self);
API_MUST_USE bool api_Spot_deserialize(api_Json *deserializer, api_Spot *out, std_buf *err, std_status *status);
void api_Deprecated_free(api_Deprecated *self);
bool api_Deprecated_eq(const api_Deprecated *a, const api_Deprecated *b);
API_MUST_USE std_buf api_Deprecated_debug(const api_Deprecated *self);
api_Deprecated api_Deprecated_default(void);
void api_Dial_free(api_Dial *self);
bool api_Dial_eq(const api_Dial *a, const api_Dial *b);
API_MUST_USE std_buf api_Dial_debug(const api_Dial *self);
api_Dial api_Dial_default(void);
API_MUST_USE bool api_Dial_turn(const api_Dial *self, uint64_t by, api_Dial *out, api_Error *err);
api_Dial api_Dial_max(const api_Dial *self);
void api_Knob_free(api_Knob *self);
bool api_Knob_eq(const api_Knob *a, const api_Knob *b);
API_MUST_USE std_buf api_Knob_debug(const api_Knob *self);
api_Knob api_Knob_default(void);
uint64_t api_Knob_doubled(const api_Knob *self);
void api_Walk_free(api_Walk *self);
bool api_Walk_eq(const api_Walk *a, const api_Walk *b);
API_MUST_USE std_buf api_Walk_debug(const api_Walk *self);
API_MUST_USE api_Walk api_Walk_default(void);
uint32_t api_Walk_step(api_Walk *self, uint32_t n, std_buf last);
uint32_t api_Walk_step_ref(api_Walk_mut self, uint32_t n, api_str_arg last, std_status *status);
API_MUST_USE std_buf api_Walk_feed(api_Walk *self, std_buf text);
std_str_ref api_Walk_feed_ref(api_Walk_mut self, std_str_ref text, std_status *status);
void api_Cell_free(api_Cell *self);
bool api_Cell_eq(const api_Cell *a, const api_Cell *b);
uint64_t api_Cell_hash(const api_Cell *self);
API_MUST_USE std_buf api_Cell_debug(const api_Cell *self);
void api_Grid_free(api_Grid *self);
bool api_Grid_eq(const api_Grid *a, const api_Grid *b);
API_MUST_USE std_buf api_Grid_debug(const api_Grid *self);
void api_Tagged_free(api_Tagged *self);
bool api_Tagged_eq(const api_Tagged *a, const api_Tagged *b);
uint64_t api_Tagged_hash(const api_Tagged *self);
int8_t api_Tagged_partial_cmp(const api_Tagged *a, const api_Tagged *b);
int8_t api_Tagged_cmp(const api_Tagged *a, const api_Tagged *b);
API_MUST_USE std_buf api_Tagged_debug(const api_Tagged *self);
void api_TaggedOuter_free(api_TaggedOuter *self);
bool api_TaggedOuter_eq(const api_TaggedOuter *a, const api_TaggedOuter *b);
uint64_t api_TaggedOuter_hash(const api_TaggedOuter *self);
void api_PathEntry_free(api_PathEntry *self);
bool api_PathEntry_eq(const api_PathEntry *a, const api_PathEntry *b);
uint64_t api_PathEntry_hash(const api_PathEntry *self);
void api_KeyFields_free(api_KeyFields *self);
bool api_KeyFields_eq(const api_KeyFields *a, const api_KeyFields *b);
uint64_t api_KeyFields_hash(const api_KeyFields *self);
void api_KeyRef_free(api_KeyRef *self);
bool api_KeyRef_eq(const api_KeyRef *a, const api_KeyRef *b, std_status *status);
uint64_t api_KeyRef_hash(const api_KeyRef *self, std_status *status);
api_Word api_Word_fixed(void);
void api_polar_Point_free(api_polar_Point *self);
bool api_polar_Point_eq(const api_polar_Point *a, const api_polar_Point *b);
API_MUST_USE std_buf api_polar_Point_debug(const api_polar_Point *self);
void api_polar_Turn_free(api_polar_Turn *self);
bool api_polar_Turn_eq(const api_polar_Turn *a, const api_polar_Turn *b);
API_MUST_USE std_buf api_polar_Turn_debug(const api_polar_Turn *self);
void api_macros_Streams_free(api_macros_Streams *self);
bool api_macros_Streams_eq(const api_macros_Streams *a, const api_macros_Streams *b);
API_MUST_USE std_buf api_macros_Streams_debug(const api_macros_Streams *self);
void api_clash_Tone_free(api_clash_Tone *self);
bool api_clash_Tone_eq(const api_clash_Tone *a, const api_clash_Tone *b);
API_MUST_USE std_buf api_clash_Tone_debug(const api_clash_Tone *self);
void api_clash_TONE_free(api_clash_TONE *self);
bool api_clash_TONE_eq(const api_clash_TONE *a, const api_clash_TONE *b);
API_MUST_USE std_buf api_clash_TONE_debug(const api_clash_TONE *self);
void api_clash_Span_free(api_clash_Span *self);
bool api_clash_Span_eq(const api_clash_Span *a, const api_clash_Span *b);
API_MUST_USE std_buf api_clash_Span_to_string(const api_clash_Span *self);
API_MUST_USE std_buf api_clash_Span_debug(const api_clash_Span *self);
uint32_t api_clash_Span_width(const api_clash_Span *self);
API_MUST_USE std_buf api_clash_Span_to_string_(const api_clash_Span *self);
void api_clash_Any_free(api_clash_Any *self);
bool api_clash_Any_eq(const api_clash_Any *a, const api_clash_Any *b);
uint64_t api_clash_Any_hash(const api_clash_Any *self);
API_MUST_USE std_buf api_clash_Any_debug(const api_clash_Any *self);
void api_clash_Break_free(api_clash_Break *self);
bool api_clash_Break_eq(const api_clash_Break *a, const api_clash_Break *b);
API_MUST_USE std_buf api_clash_Break_debug(const api_clash_Break *self);
api_clash_Break api_clash_Break_Sp(void);
api_clash_Break api_clash_Break_SP(void);
void api_clash_Malformed_free(api_clash_Malformed *self);
bool api_clash_Malformed_eq(const api_clash_Malformed *a, const api_clash_Malformed *b);
API_MUST_USE std_buf api_clash_Malformed_to_string(const api_clash_Malformed *self);
API_MUST_USE std_buf api_clash_Malformed_debug(const api_clash_Malformed *self);
bool api_clash_Malformed_is(const api_clash_Malformed *self, uint8_t at);
void api_clash_Described_free(api_clash_Described *self);
bool api_clash_Described_eq(const api_clash_Described *a, const api_clash_Described *b);
API_MUST_USE std_buf api_clash_Described_to_string(const api_clash_Described *self);
API_MUST_USE std_buf api_clash_Described_debug(const api_clash_Described *self);
void api_clash_Errno_free(api_clash_Errno *self);
bool api_clash_Errno_eq(const api_clash_Errno *a, const api_clash_Errno *b);
API_MUST_USE std_buf api_clash_Errno_debug(const api_clash_Errno *self);
api_clash_Errno api_clash_Errno_NULL(void);
void api_clash_Escaped_free(api_clash_Escaped *self);
bool api_clash_Escaped_eq(const api_clash_Escaped *a, const api_clash_Escaped *b);
API_MUST_USE std_buf api_clash_Escaped_debug(const api_clash_Escaped *self);
uint8_t api_clash_Escaped_delete_(const api_clash_Escaped *self, uint8_t new_, uint8_t new_2);
uint8_t api_clash_Escaped_delete(const api_clash_Escaped *self);
void api_clash_Underscored_free(api_clash_Underscored *self);
bool api_clash_Underscored_eq(const api_clash_Underscored *a, const api_clash_Underscored *b);
API_MUST_USE std_buf api_clash_Underscored_debug(const api_clash_Underscored *self);
api_clash_Underscored api_clash_Underscored_default(void);
void api_Core_free(api_Core *self);
void api_Rung_free(api_Rung *self);
bool api_Rung_eq(const api_Rung *a, const api_Rung *b);
int8_t api_Rung_partial_cmp(const api_Rung *a, const api_Rung *b);
int8_t api_Rung_cmp(const api_Rung *a, const api_Rung *b);
API_MUST_USE std_buf api_Rung_debug(const api_Rung *self);
void api_Choice_free(api_Choice *self);
void api_Array_free(api_Array *self);
void api_Platform_free(api_Platform *self);
void api_Placement_free(api_Placement *self);
bool api_Shape_eq(const api_Shape *a, const api_Shape *b);
API_MUST_USE std_buf api_Shape_debug(const api_Shape *self);
api_option_Shape api_Shape_value_of(std_buf name);
api_option_Shape api_Shape_value_of_ref(api_str_arg name, std_status *status);
API_MUST_USE api_vec_Shape api_Shape_ALL(void);
API_MUST_USE api_vec_Shape api_Shape_BOTH(void);
void api_Event_free(api_Event *self);
bool api_Event_eq(const api_Event *a, const api_Event *b);
API_MUST_USE std_buf api_Event_debug(const api_Event *self);
void api_Clash_free(api_Clash *self);
bool api_Clash_eq(const api_Clash *a, const api_Clash *b);
API_MUST_USE std_buf api_Clash_debug(const api_Clash *self);
api_option_Point api_Clash_point(const api_Clash *self);
api_option_Point api_Clash_point_ref(api_Clash_ref self, std_status *status);
API_MUST_USE api_Clash api_Clash_of(double value);
API_MUST_USE std_buf api_Clash_bytes(const api_Clash *self);
API_MUST_USE std_buf api_Clash_bytes_ref(api_Clash_ref self, std_status *status);
API_MUST_USE api_Reading api_Clash_reading(const api_Clash *self, uint32_t kotlin);
API_MUST_USE api_Reading api_Clash_reading_ref(api_Clash_ref self, uint32_t kotlin, std_status *status);
API_MUST_USE api_vec_vec_u32 api_Clash_listed(api_vec_u32 java, uint32_t kotlin, uint32_t *kotlin_out);
API_MUST_USE api_vec_vec_u32 api_Clash_listed_ref(api_vec_u32 java, api_u32_mut kotlin, std_status *status);
typedef struct api_Clash_after_future api_Clash_after_future;
API_MUST_USE api_Clash_after_future *api_Clash_after(std_foreign_future first, double kotlin);
API_MUST_USE std_poll api_Clash_after_start(std_foreign_future first, double kotlin, api_Clash *out, api_Clash_after_future **future);
API_MUST_USE std_poll api_Clash_after_poll(api_Clash_after_future *future, std_waker waker, api_Clash *out);
void api_Clash_after_future_free(api_Clash_after_future *future);
API_MUST_USE std_buf api_Clash_joined(const api_Clash *self, std_buf lent, std_buf owned, std_buf maybe);
API_MUST_USE std_buf api_Clash_joined_ref(api_Clash_ref self, api_bytes_arg lent, std_buf owned, std_buf maybe, std_status *status);
typedef struct api_Clash_tagged_future api_Clash_tagged_future;
API_MUST_USE api_Clash_tagged_future *api_Clash_tagged(const api_Clash *self, std_buf tag);
API_MUST_USE std_poll api_Clash_tagged_start(const api_Clash *self, std_buf tag, std_buf *out, api_Clash_tagged_future **future);
API_MUST_USE std_poll api_Clash_tagged_poll(api_Clash_tagged_future *future, std_waker waker, std_buf *out);
void api_Clash_tagged_future_free(api_Clash_tagged_future *future);
API_MUST_USE api_Clash_tagged_future *api_Clash_tagged_ref(api_Clash_ref self, std_str_ref tag, std_status *status);
API_MUST_USE std_poll api_Clash_tagged_start_ref(api_Clash_ref self, std_str_ref tag, std_buf *out, api_Clash_tagged_future **future, std_status *status);
api_Stamp api_Clash_stamp(const api_Clash *self, uint64_t kotlin);
api_Stamp api_Clash_stamp_ref(api_Clash_ref self, uint64_t kotlin, std_status *status);
api_Moment api_Clash_moment(const api_Clash *self, uint64_t kotlin);
api_Moment api_Clash_moment_ref(api_Clash_ref self, uint64_t kotlin, std_status *status);
API_MUST_USE api_Clash api_Clash_at(api_Point api);
API_MUST_USE std_buf api_Clash_describe(const api_Clash *self, std_buf text, uint32_t n, api_Shape shape, uint32_t out_, uint32_t *out_out);
API_MUST_USE std_buf api_Clash_describe_ref(api_Clash_ref self, api_str_arg text, uint32_t n, api_Shape shape, api_u32_mut out_, std_status *status);
void api_Stage_free(api_Stage *self);
bool api_Stage_eq(const api_Stage *a, const api_Stage *b);
API_MUST_USE std_buf api_Stage_debug(const api_Stage *self);
void api_Error_free(api_Error *self);
bool api_Error_eq(const api_Error *a, const api_Error *b);
API_MUST_USE std_buf api_Error_to_string(const api_Error *self);
API_MUST_USE std_buf api_Error_debug(const api_Error *self);
bool api_Status_2_eq(const api_Status_2 *a, const api_Status_2 *b);
API_MUST_USE std_buf api_Status_2_debug(const api_Status_2 *self);
void api_Badging_free(api_Badging *self);
API_MUST_USE api_Badging api_Badging_default(void);
API_MUST_USE api_Badging api_Badging_default_homed(void);
API_MUST_USE api_Badge *api_Badging_badge(const api_Badging *self, std_status *status);
API_MUST_USE api_Badge *api_Badging_badge_homed(const api_Badging *self, std_status *status);
bool api_Badging_on_own_thread(const api_Badging *self, std_status *status);
API_MUST_USE api_Local *api_Badging_local(const api_Badging *self, std_status *status);
API_MUST_USE api_Local *api_Badging_local_homed(const api_Badging *self, std_status *status);
void api_ByteItem_free(api_ByteItem *self);
void api_Labelled_free(api_Labelled *self);
bool api_Labelled_eq(const api_Labelled *a, const api_Labelled *b);
API_MUST_USE std_buf api_Labelled_debug(const api_Labelled *self);
bool api_Family_eq(const api_Family *a, const api_Family *b);
API_MUST_USE std_buf api_Family_debug(const api_Family *self);
bool api_VecClashTone_eq(const api_VecClashTone *a, const api_VecClashTone *b);
API_MUST_USE std_buf api_VecClashTone_debug(const api_VecClashTone *self);
void api_b_free(api_b *self);
bool api_b_eq(const api_b *a, const api_b *b);
API_MUST_USE std_buf api_b_debug(const api_b *self);
void api_Builtin_free(api_Builtin *self);
bool api_Builtin_eq(const api_Builtin *a, const api_Builtin *b);
void api_Rank_free(api_Rank *self);
bool api_Rank_eq(const api_Rank *a, const api_Rank *b);
int8_t api_Rank_partial_cmp(const api_Rank *a, const api_Rank *b);
int8_t api_Rank_cmp(const api_Rank *a, const api_Rank *b);
API_MUST_USE std_buf api_Rank_debug(const api_Rank *self);
bool api_Tier_eq(const api_Tier *a, const api_Tier *b);
int8_t api_Tier_partial_cmp(const api_Tier *a, const api_Tier *b);
int8_t api_Tier_cmp(const api_Tier *a, const api_Tier *b);
API_MUST_USE std_buf api_Tier_debug(const api_Tier *self);
void api_Lamp_free(api_Lamp *self);
bool api_Lamp_eq(const api_Lamp *a, const api_Lamp *b);
API_MUST_USE std_buf api_Lamp_debug(const api_Lamp *self);
bool api_Lamp_toggle(api_Lamp *self);
bool api_Lamp_toggle_ref(api_Lamp_mut self, std_status *status);
void api_Marks_free(api_Marks *self);
bool api_Marks_eq(const api_Marks *a, const api_Marks *b);
API_MUST_USE std_buf api_Marks_debug(const api_Marks *self);
void api_TagChoice_free(api_TagChoice *self);
bool api_TagChoice_eq(const api_TagChoice *a, const api_TagChoice *b);
uint64_t api_TagChoice_hash(const api_TagChoice *self);
bool api_TagAlias_eq(const api_TagAlias *a, const api_TagAlias *b);
uint64_t api_TagAlias_hash(const api_TagAlias *self);
void api_clash_Candidate_free(api_clash_Candidate *self);
bool api_clash_Candidate_eq(const api_clash_Candidate *a, const api_clash_Candidate *b);
API_MUST_USE std_buf api_clash_Candidate_debug(const api_clash_Candidate *self);
bool api_clash_Level_eq(const api_clash_Level *a, const api_clash_Level *b);
API_MUST_USE std_buf api_clash_Level_debug(const api_clash_Level *self);
api_clash_Level api_clash_Level_default(void);
uint8_t api_clash_Level_index(const api_clash_Level *self);
void api_clash_Tag_free(api_clash_Tag *self);
bool api_clash_Tag_eq(const api_clash_Tag *a, const api_clash_Tag *b);
API_MUST_USE std_buf api_clash_Tag_debug(const api_clash_Tag *self);
uint32_t api_clash_Tag_number(const api_clash_Tag *self);
bool api_clash_Op_eq(const api_clash_Op *a, const api_clash_Op *b);
API_MUST_USE std_buf api_clash_Op_debug(const api_clash_Op *self);
void api_clash_Change_free(api_clash_Change *self);
bool api_clash_Change_eq(const api_clash_Change *a, const api_clash_Change *b);
API_MUST_USE std_buf api_clash_Change_debug(const api_clash_Change *self);
void api_clash_Tank_free(api_clash_Tank *self);
bool api_clash_Tank_eq(const api_clash_Tank *a, const api_clash_Tank *b);
API_MUST_USE std_buf api_clash_Tank_debug(const api_clash_Tank *self);
typedef struct api_clash_Tank_awaited_future api_clash_Tank_awaited_future;
API_MUST_USE api_clash_Tank_awaited_future *api_clash_Tank_awaited(api_payload_future future_);
API_MUST_USE std_poll api_clash_Tank_awaited_start(api_payload_future future_, api_payload *out, api_clash_Tank_awaited_future **future);
API_MUST_USE std_poll api_clash_Tank_awaited_poll(api_clash_Tank_awaited_future *future, std_waker waker, api_payload *out);
void api_clash_Tank_awaited_future_free(api_clash_Tank_awaited_future *future);
void api_clash_Shift_free(api_clash_Shift_ *self);
bool api_clash_Shift_eq(const api_clash_Shift_ *a, const api_clash_Shift_ *b);
API_MUST_USE std_buf api_clash_Shift_debug(const api_clash_Shift_ *self);
void api_Board_free(api_Board *self);
void api_Board_drop(api_Board *self, std_status *status);
static inline api_Board_ref api_Board_as_ref(const api_Board *self) {
	api_Board_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Board_mut api_Board_as_mut(api_Board *self) {
	api_Board_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Board *api_Board_new(api_vec_tuple_string_Counter counters, std_status *status);
API_MUST_USE api_vec_tuple_string_Counter api_Board_into_counters(api_Board *self, std_status *status);
API_MUST_USE api_vec_tuple_string_Counter api_Board_ranked(const api_Board *self, std_status *status);
API_MUST_USE api_vec_tuple_string_Counter api_Board_ranked_ref(api_Board_ref self, std_status *status);
API_MUST_USE api_Counter *api_Board_best(const api_Board *self, std_status *status);
API_MUST_USE api_Counter *api_Board_best_ref(api_Board_ref self, std_status *status);
void api_Tab_free(api_Tab *self);
void api_Tab_drop(api_Tab *self, std_status *status);
API_MUST_USE api_Ledger *api_Tab_ledger_get(const api_Tab *self, std_status *status);
API_MUST_USE std_buf api_Tab_label_get(const api_Tab *self, std_status *status);
void api_Receipt_free(api_Receipt *self);
void api_Receipt_drop(api_Receipt *self, std_status *status);
API_MUST_USE api_Receipt *api_Receipt_clone(const api_Receipt *self, std_status *status);
uint32_t api_Receipt_count(const api_Receipt *self, std_status *status);
void api_Draft_free(api_Draft *self);
void api_Draft_drop(api_Draft *self, std_status *status);
bool api_Draft_edited(const api_Draft *self, std_status *status);
API_MUST_USE std_buf api_Draft_describe(const api_Draft *self, std_status *status);
uint32_t api_Draft_commit(api_Draft *self, std_status *status);
API_MUST_USE std_buf api_Draft_title_get(const api_Draft *self, std_status *status);
void api_Draft_title_set(api_Draft *self, std_buf value, std_status *status);
uint32_t api_Draft_lines(const api_Draft *self, std_status *status);
void api_Draft_write(api_Draft *self, std_buf line, std_status *status);
void api_Draft_write_ref(api_Draft *self, api_str_arg line, std_status *status);
void api_Filed_Receipt_free(api_Filed_Receipt *self);
void api_Filed_Receipt_drop(api_Filed_Receipt *self, std_status *status);
API_MUST_USE api_Filed_Receipt *api_Filed_Receipt_clone(const api_Filed_Receipt *self, std_status *status);
uint32_t api_Filed_Receipt_count(const api_Filed_Receipt *self, std_status *status);
void api_Pad_u16_free(api_Pad_u16 *self);
static inline api_Pad_u16_ref api_Pad_u16_as_ref(const api_Pad_u16 *self) {
	api_Pad_u16_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Pad_u16_mut api_Pad_u16_as_mut(api_Pad_u16 *self) {
	api_Pad_u16_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Pad_u16 *api_Pad_u16_wide(void);
uint16_t api_Pad_u16_tag(const api_Pad_u16 *self, std_status *status);
uint16_t api_Pad_u16_tag_ref(api_Pad_u16_ref self, std_status *status);
uint16_t api_Pad_u16_title(const api_Pad_u16 *self, std_status *status);
uint16_t api_Pad_u16_title_ref(api_Pad_u16_ref self, std_status *status);
API_MUST_USE std_buf api_Pad_u16_title_get(const api_Pad_u16 *self, std_status *status);
api_string_ref api_Pad_u16_title_get_ref(api_Pad_u16_ref self, std_status *status);
uint32_t api_Pad_u16_lines(const api_Pad_u16 *self, std_status *status);
uint32_t api_Pad_u16_lines_ref(api_Pad_u16_ref self, std_status *status);
API_MUST_USE std_buf api_Pad_u16_describe(const api_Pad_u16 *self, std_status *status);
API_MUST_USE std_buf api_Pad_u16_describe_ref(api_Pad_u16_ref self, std_status *status);
void api_Pad_u8_free(api_Pad_u8 *self);
static inline api_Pad_u8_ref api_Pad_u8_as_ref(const api_Pad_u8 *self) {
	api_Pad_u8_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Pad_u8_mut api_Pad_u8_as_mut(api_Pad_u8 *self) {
	api_Pad_u8_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Pad_u8 *api_Pad_u8_small(void);
API_MUST_USE std_buf api_Pad_u8_describe(const api_Pad_u8 *self, std_status *status);
API_MUST_USE std_buf api_Pad_u8_describe_ref(api_Pad_u8_ref self, std_status *status);
API_MUST_USE std_buf api_Pad_u8_title_get(const api_Pad_u8 *self, std_status *status);
api_string_ref api_Pad_u8_title_get_ref(api_Pad_u8_ref self, std_status *status);
uint32_t api_Pad_u8_lines(const api_Pad_u8 *self, std_status *status);
uint32_t api_Pad_u8_lines_ref(api_Pad_u8_ref self, std_status *status);
void api_Layered_free(api_Layered *self);
static inline api_Layered_ref api_Layered_as_ref(const api_Layered *self) {
	api_Layered_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Layered_mut api_Layered_as_mut(api_Layered *self) {
	api_Layered_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Layered *api_Layered_new(void);
API_MUST_USE std_buf api_Layered_title_get(const api_Layered *self, std_status *status);
api_string_ref api_Layered_title_get_ref(api_Layered_ref self, std_status *status);
uint32_t api_Layered_lines(const api_Layered *self, std_status *status);
uint32_t api_Layered_lines_ref(api_Layered_ref self, std_status *status);
void api_Marker_free(api_Marker *self);
void api_Marker_drop(api_Marker *self, std_status *status);
static inline api_Marker_ref api_Marker_as_ref(const api_Marker *self) {
	api_Marker_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Marker_mut api_Marker_as_mut(api_Marker *self) {
	api_Marker_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Marker *api_Marker_new(std_buf label, int32_t x, int32_t y);
API_MUST_USE api_Marker *api_Marker_new_ref(api_str_arg label, int32_t x, int32_t y, std_status *status);
API_MUST_USE std_buf api_Marker_label(const api_Marker *self, std_status *status);
API_MUST_USE std_buf api_Marker_label_ref(api_Marker_ref self, std_status *status);
int32_t api_Marker_x(const api_Marker *self, std_status *status);
int32_t api_Marker_x_ref(api_Marker_ref self, std_status *status);
int32_t api_Marker_y(void);
int32_t api_Marker_x_get(const api_Marker *self, std_status *status);
int32_t api_Marker_x_get_ref(api_Marker_ref self, std_status *status);
void api_Marker_x_set(api_Marker *self, int32_t value, std_status *status);
void api_Marker_x_set_ref(api_Marker_mut self, int32_t value, std_status *status);
int32_t api_Marker_y_get(const api_Marker *self, std_status *status);
int32_t api_Marker_y_get_ref(api_Marker_ref self, std_status *status);
void api_Marker_y_set(api_Marker *self, int32_t value, std_status *status);
void api_Marker_y_set_ref(api_Marker_mut self, int32_t value, std_status *status);
api_Point api_Marker_offset(const api_Marker *self, int32_t dx, int32_t dy, std_status *status);
api_Point api_Marker_offset_ref(api_Marker_ref self, int32_t dx, int32_t dy, std_status *status);
void api_Batch_free(api_Batch *self);
void api_Batch_drop(api_Batch *self, std_status *status);
static inline api_Batch_ref api_Batch_as_ref(const api_Batch *self) {
	api_Batch_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Batch_mut api_Batch_as_mut(api_Batch *self) {
	api_Batch_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Batch *api_Batch_new(void);
bool api_Batch_push(api_Batch *self, uint32_t v, std_status *status);
bool api_Batch_push_ref(api_Batch_mut self, uint32_t v, std_status *status);
size_t api_Batch_capacity(const api_Batch *self, std_status *status);
size_t api_Batch_capacity_ref(api_Batch_ref self, std_status *status);
void api_Batch_2_free(api_Batch_2 *self);
void api_Batch_2_drop(api_Batch_2 *self, std_status *status);
static inline api_Batch_2_ref api_Batch_2_as_ref(const api_Batch_2 *self) {
	api_Batch_2_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Batch_2_mut api_Batch_2_as_mut(api_Batch_2 *self) {
	api_Batch_2_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Batch_2 *api_Batch_2_new(void);
bool api_Batch_2_push(api_Batch_2 *self, uint32_t v, std_status *status);
bool api_Batch_2_push_ref(api_Batch_2_mut self, uint32_t v, std_status *status);
size_t api_Batch_2_capacity(const api_Batch_2 *self, std_status *status);
size_t api_Batch_2_capacity_ref(api_Batch_2_ref self, std_status *status);
void api_Waiter_free(api_Waiter *self);
void api_Waiter_drop(api_Waiter *self, std_status *status);
static inline api_Waiter_ref api_Waiter_as_ref(const api_Waiter *self) {
	api_Waiter_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Waiter_mut api_Waiter_as_mut(api_Waiter *self) {
	api_Waiter_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Waiter *api_Waiter_new(std_waker waker_);
API_MUST_USE std_waker api_Waiter_waker(const api_Waiter *self, std_status *status);
API_MUST_USE std_waker api_Waiter_waker_ref(api_Waiter_ref self, std_status *status);
API_MUST_USE std_waker api_Waiter_context(const api_Waiter *self, std_status *status);
API_MUST_USE std_waker api_Waiter_context_ref(api_Waiter_ref self, std_status *status);
typedef struct api_Waiter_poll_future_future api_Waiter_poll_future_future;
API_MUST_USE api_Waiter_poll_future_future *api_Waiter_poll_future(std_foreign_future future_);
API_MUST_USE std_poll api_Waiter_poll_future_start(std_foreign_future future_, api_Waiter_poll_future_future **future);
API_MUST_USE std_poll api_Waiter_poll_future_poll(api_Waiter_poll_future_future *future, std_waker waker);
void api_Waiter_poll_future_future_free(api_Waiter_poll_future_future *future);
void api_Feed_free(api_Feed *self);
void api_Feed_drop(api_Feed *self, std_status *status);
static inline api_Feed_ref api_Feed_as_ref(const api_Feed *self) {
	api_Feed_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Feed_mut api_Feed_as_mut(api_Feed *self) {
	api_Feed_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
typedef struct api_Feed_next_future api_Feed_next_future;
API_MUST_USE api_Feed_next_future *api_Feed_next(api_Feed *self, std_status *status);
API_MUST_USE std_poll api_Feed_next_start(api_Feed *self, std_buf *out, api_Error *err, api_Feed_next_future **future, std_status *status);
API_MUST_USE std_poll api_Feed_next_poll(api_Feed_next_future *future, std_waker waker, std_buf *out, api_Error *err);
void api_Feed_next_future_free(api_Feed_next_future *future);
API_MUST_USE api_Feed_next_future *api_Feed_next_ref(api_Feed_mut self, std_status *status);
API_MUST_USE std_poll api_Feed_next_start_ref(api_Feed_mut self, std_buf *out, api_Error *err, api_Feed_next_future **future, std_status *status);
void api_Countdown_free(api_Countdown *self);
void api_Countdown_drop(api_Countdown *self, std_status *status);
static inline api_Countdown_ref api_Countdown_as_ref(const api_Countdown *self) {
	api_Countdown_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Countdown_mut api_Countdown_as_mut(api_Countdown *self) {
	api_Countdown_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Countdown *api_Countdown_new(uint32_t from);
API_MUST_USE api_Countdown *api_Countdown_told(uint32_t from, api_Log log);
typedef struct api_Countdown_next_future api_Countdown_next_future;
API_MUST_USE api_Countdown_next_future *api_Countdown_next(api_Countdown *self, std_status *status);
API_MUST_USE std_poll api_Countdown_next_start(api_Countdown *self, api_option_u32 *out, api_Countdown_next_future **future, std_status *status);
API_MUST_USE std_poll api_Countdown_next_poll(api_Countdown_next_future *future, std_waker waker, api_option_u32 *out);
void api_Countdown_next_future_free(api_Countdown_next_future *future);
API_MUST_USE api_Countdown_next_future *api_Countdown_next_ref(api_Countdown_mut self, std_status *status);
API_MUST_USE std_poll api_Countdown_next_start_ref(api_Countdown_mut self, api_option_u32 *out, api_Countdown_next_future **future, std_status *status);
void api_Retired_free(api_Retired *self);
void api_Retired_drop(api_Retired *self, std_status *status);
static inline api_Retired_ref api_Retired_as_ref(const api_Retired *self) {
	api_Retired_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Retired_mut api_Retired_as_mut(api_Retired *self) {
	api_Retired_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Retired *api_Retired_new(uint32_t from);
typedef struct api_Retired_next_future api_Retired_next_future;
API_MUST_USE api_Retired_next_future *api_Retired_next(api_Retired *self, std_status *status);
API_MUST_USE std_poll api_Retired_next_start(api_Retired *self, api_option_u32 *out, api_Retired_next_future **future, std_status *status);
API_MUST_USE std_poll api_Retired_next_poll(api_Retired_next_future *future, std_waker waker, api_option_u32 *out);
void api_Retired_next_future_free(api_Retired_next_future *future);
API_MUST_USE api_Retired_next_future *api_Retired_next_ref(api_Retired_mut self, std_status *status);
API_MUST_USE std_poll api_Retired_next_start_ref(api_Retired_mut self, api_option_u32 *out, api_Retired_next_future **future, std_status *status);
void api_Folio_free(api_Folio *self);
void api_Folio_drop(api_Folio *self, std_status *status);
static inline api_Folio_ref api_Folio_as_ref(const api_Folio *self) {
	api_Folio_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Folio_mut api_Folio_as_mut(api_Folio *self) {
	api_Folio_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
uint16_t api_Folio_page_get(const api_Folio *self, std_status *status);
uint16_t api_Folio_page_get_ref(api_Folio_ref self, std_status *status);
void api_Folio_page_set(api_Folio *self, uint16_t value, std_status *status);
void api_Folio_page_set_ref(api_Folio_mut self, uint16_t value, std_status *status);
API_MUST_USE std_buf api_Folio_title_get(const api_Folio *self, std_status *status);
API_MUST_USE std_buf api_Folio_title_get_ref(api_Folio_ref self, std_status *status);
void api_Folio_title_set(api_Folio *self, std_buf value, std_status *status);
void api_Folio_title_set_ref(api_Folio_mut self, std_buf value, std_status *status);
API_MUST_USE std_buf api_Folio_note_get(const api_Folio *self, std_status *status);
API_MUST_USE std_buf api_Folio_note_get_ref(api_Folio_ref self, std_status *status);
void api_Folio_note_set(api_Folio *self, std_buf value, std_status *status);
void api_Folio_note_set_ref(api_Folio_mut self, std_buf value, std_status *status);
API_MUST_USE api_Hasp *api_Folio_hasp_get(const api_Folio *self, std_status *status);
api_Hasp_ref api_Folio_hasp_get_ref(api_Folio_ref self, std_status *status);
void api_Folio_hasp_set(api_Folio *self, api_Hasp *value, std_status *status);
void api_Folio_hasp_set_ref(api_Folio_mut self, api_Hasp *value, std_status *status);
API_MUST_USE api_Hasp *api_Folio_dock_get(const api_Folio *self, std_status *status);
api_Hasp_ref api_Folio_dock_get_ref(api_Folio_ref self, std_status *status);
API_MUST_USE api_Folio *api_Folio_new(uint16_t page, std_buf title);
API_MUST_USE api_Folio *api_Folio_new_ref(uint16_t page, api_str_arg title, std_status *status);
uint8_t api_Folio_seed(const api_Folio *self, std_status *status);
uint8_t api_Folio_seed_ref(api_Folio_ref self, std_status *status);
void api_Moor_free(api_Moor *self);
void api_Moor_drop(api_Moor *self, std_status *status);
static inline api_Moor_ref api_Moor_as_ref(const api_Moor *self) {
	api_Moor_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Moor_mut api_Moor_as_mut(api_Moor *self) {
	api_Moor_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Hasp *api_Moor_hasp_get(const api_Moor *self, std_status *status);
api_Hasp_ref api_Moor_hasp_get_ref(api_Moor_ref self, std_status *status);
API_MUST_USE api_Moor *api_Moor_new(bool set);
void api_Moor_reset(api_Moor *self, std_status *status);
void api_Moor_reset_ref(api_Moor_mut self, std_status *status);
void api_Logger_free(api_Logger *self);
static inline api_Logger_ref api_Logger_as_ref(const api_Logger *self) {
	api_Logger_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Logger_mut api_Logger_as_mut(api_Logger *self) {
	api_Logger_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Logger *api_Logger_new(api_Log sink);
bool api_Logger_write(const api_Logger *self, std_buf line, std_status *status);
bool api_Logger_write_ref(api_Logger_ref self, api_str_arg line, std_status *status);
bool api_Logger_write_from_thread(const api_Logger *self, std_buf line, std_status *status);
bool api_Logger_write_from_thread_ref(api_Logger_ref self, api_str_arg line, std_status *status);
void api_Journal_free(api_Journal *self);
void api_Journal_drop(api_Journal *self, std_status *status);
static inline api_Journal_ref api_Journal_as_ref(const api_Journal *self) {
	api_Journal_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Journal_mut api_Journal_as_mut(api_Journal *self) {
	api_Journal_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Journal *api_Journal_new(api_Log sink);
void api_Journal_redirect(api_Journal *self, api_Log sink, std_status *status);
void api_Journal_redirect_ref(api_Journal_mut self, api_Log sink, std_status *status);
bool api_Journal_write(const api_Journal *self, std_buf line, std_status *status);
bool api_Journal_write_ref(api_Journal_ref self, api_str_arg line, std_status *status);
void api_Epilogue_free(api_Epilogue *self);
void api_Epilogue_drop(api_Epilogue *self, std_status *status);
static inline api_Epilogue_ref api_Epilogue_as_ref(const api_Epilogue *self) {
	api_Epilogue_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Epilogue_mut api_Epilogue_as_mut(api_Epilogue *self) {
	api_Epilogue_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Epilogue *api_Epilogue_new(api_Log sink, uint32_t id);
void api_Epilogue_redirect(api_Epilogue *self, api_Log sink, std_status *status);
void api_Epilogue_redirect_ref(api_Epilogue_mut self, api_Log sink, std_status *status);
void api_Wrapped_free(api_Wrapped *self);
void api_Wrapped_drop(api_Wrapped *self, std_status *status);
static inline api_Wrapped_ref api_Wrapped_as_ref(const api_Wrapped *self) {
	api_Wrapped_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Wrapped_mut api_Wrapped_as_mut(api_Wrapped *self) {
	api_Wrapped_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Wrapped *api_Wrapped_new(uint64_t n);
uint64_t api_Wrapped_n_get(const api_Wrapped *self, std_status *status);
uint64_t api_Wrapped_n_get_ref(api_Wrapped_ref self, std_status *status);
void api_Wrapped_n_set(api_Wrapped *self, uint64_t value, std_status *status);
void api_Wrapped_n_set_ref(api_Wrapped_mut self, uint64_t value, std_status *status);
bool api_Wrapped_on_get(const api_Wrapped *self, std_status *status);
bool api_Wrapped_on_get_ref(api_Wrapped_ref self, std_status *status);
void api_Wrapped_on_set(api_Wrapped *self, bool value, std_status *status);
void api_Wrapped_on_set_ref(api_Wrapped_mut self, bool value, std_status *status);
uint64_t api_Wrapped_count(const api_Wrapped *self, std_status *status);
uint64_t api_Wrapped_count_ref(api_Wrapped_ref self, std_status *status);
void api_Wrapped_recount(api_Wrapped *self, uint64_t n, std_status *status);
void api_Wrapped_recount_ref(api_Wrapped_mut self, uint64_t n, std_status *status);
uint64_t api_Wrapped_steps(const api_Wrapped *self, std_status *status);
uint64_t api_Wrapped_steps_ref(api_Wrapped_ref self, std_status *status);
uint32_t api_Wrapped_locals(const api_Wrapped *self, std_status *status);
uint32_t api_Wrapped_locals_ref(api_Wrapped_ref self, std_status *status);
uint32_t api_Wrapped_visit(const api_Wrapped *self, std_status *status);
uint32_t api_Wrapped_visit_ref(api_Wrapped_ref self, std_status *status);
API_MUST_USE api_Plain *api_Wrapped_again(const api_Wrapped *self, std_status *status);
API_MUST_USE api_Plain *api_Wrapped_again_ref(api_Wrapped_ref self, std_status *status);
API_MUST_USE api_Plain *api_Wrapped_again_if_on(const api_Wrapped *self, std_status *status);
API_MUST_USE api_Plain *api_Wrapped_again_if_on_ref(api_Wrapped_ref self, std_status *status);
api_PlainFields api_Wrapped_fields(const api_Wrapped *self, std_status *status);
api_PlainFields api_Wrapped_fields_ref(api_Wrapped_ref self, std_status *status);
API_MUST_USE api_PlainState *api_Wrapped_state(const api_Wrapped *self, std_status *status);
API_MUST_USE api_PlainState *api_Wrapped_state_ref(api_Wrapped_ref self, std_status *status);
API_MUST_USE api_vec_u64 api_Wrapped_beside(const api_Wrapped *self, std_buf text, std_status *status);
API_MUST_USE api_vec_u64 api_Wrapped_beside_ref(api_Wrapped_ref self, api_str_arg text, std_status *status);
void api_Relabeled_free(api_Relabeled *self);
static inline api_Relabeled_ref api_Relabeled_as_ref(const api_Relabeled *self) {
	api_Relabeled_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Relabeled_mut api_Relabeled_as_mut(api_Relabeled *self) {
	api_Relabeled_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Relabeled *api_Relabeled_new(std_buf label);
API_MUST_USE api_Labeled *api_Relabeled_labeled(const api_Relabeled *self, std_status *status);
api_Labeled_ref api_Relabeled_labeled_ref(api_Relabeled_ref self, std_status *status);
void api_Buffer_free(api_Buffer *self);
void api_Buffer_drop(api_Buffer *self, std_status *status);
static inline api_Buffer_ref api_Buffer_as_ref(const api_Buffer *self) {
	api_Buffer_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Buffer_mut api_Buffer_as_mut(api_Buffer *self) {
	api_Buffer_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Buffer *api_Buffer_new(uint32_t len);
void api_Buffer_blank(api_Buffer *self, std_status *status);
void api_Buffer_blank_ref(api_Buffer_mut self, std_status *status);
bool api_Buffer_zeroed(const api_Buffer *self, std_status *status);
bool api_Buffer_zeroed_ref(api_Buffer_ref self, std_status *status);
void api_LocalWaiter_free(api_LocalWaiter *self);
void api_LocalWaiter_drop(api_LocalWaiter *self, std_status *status);
static inline api_LocalWaiter_ref api_LocalWaiter_as_ref(const api_LocalWaiter *self) {
	api_LocalWaiter_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_LocalWaiter_mut api_LocalWaiter_as_mut(api_LocalWaiter *self) {
	api_LocalWaiter_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_LocalWaiter *api_LocalWaiter_new(std_waker waker_);
API_MUST_USE api_LocalWaiter *api_LocalWaiter_new_homed(std_waker waker_);
typedef struct api_LocalWaiter_poll_ready_future api_LocalWaiter_poll_ready_future;
API_MUST_USE api_LocalWaiter_poll_ready_future *api_LocalWaiter_poll_ready(uint32_t n);
API_MUST_USE std_poll api_LocalWaiter_poll_ready_start(uint32_t n, uint32_t *out, api_LocalWaiter_poll_ready_future **future);
API_MUST_USE std_poll api_LocalWaiter_poll_ready_poll(api_LocalWaiter_poll_ready_future *future, std_waker waker, uint32_t *out, std_status *status);
void api_LocalWaiter_poll_ready_future_free(api_LocalWaiter_poll_ready_future *future);
API_MUST_USE api_LocalWaiter_poll_ready_future *api_LocalWaiter_poll_ready_homed(uint32_t n);
API_MUST_USE std_poll api_LocalWaiter_poll_ready_start_homed(uint32_t n, uint32_t *out, api_LocalWaiter_poll_ready_future **future);
void api_Retry_free(api_Retry *self);
void api_Retry_drop(api_Retry *self, std_status *status);
static inline api_Retry_ref api_Retry_as_ref(const api_Retry *self) {
	api_Retry_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Retry_mut api_Retry_as_mut(api_Retry *self) {
	api_Retry_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
api_option_u32 api_Retry_limit_get(const api_Retry *self, std_status *status);
api_option_u32 api_Retry_limit_get_ref(api_Retry_ref self, std_status *status);
void api_Retry_limit_set(api_Retry *self, api_option_u32 value, std_status *status);
void api_Retry_limit_set_ref(api_Retry_mut self, api_option_u32 value, std_status *status);
api_option_u32 api_Retry_delay_get(const api_Retry *self, std_status *status);
api_option_u32 api_Retry_delay_get_ref(api_Retry_ref self, std_status *status);
void api_Retry_delay_set(api_Retry *self, api_option_u32 value, std_status *status);
void api_Retry_delay_set_ref(api_Retry_mut self, api_option_u32 value, std_status *status);
API_MUST_USE api_Retry *api_Retry_new(api_option_u32 limit);
uint32_t api_Retry_limit(const api_Retry *self, std_status *status);
uint32_t api_Retry_limit_ref(api_Retry_ref self, std_status *status);
uint32_t api_Retry_delay(const api_Retry *self, std_status *status);
uint32_t api_Retry_delay_ref(api_Retry_ref self, std_status *status);
void api_Retry_set_limit(api_Retry *self, uint32_t limit, std_status *status);
void api_Retry_set_limit_ref(api_Retry_mut self, uint32_t limit, std_status *status);
void api_Digest_free(api_Digest *self);
void api_Digest_drop(api_Digest *self, std_status *status);
static inline api_Digest_ref api_Digest_as_ref(const api_Digest *self) {
	api_Digest_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Digest_mut api_Digest_as_mut(api_Digest *self) {
	api_Digest_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
api_array_u8_4 api_Digest_sum_get(const api_Digest *self, std_status *status);
api_array_u8_4 api_Digest_sum_get_ref(api_Digest_ref self, std_status *status);
void api_Digest_sum_set(api_Digest *self, api_array_u8_4 value, std_status *status);
void api_Digest_sum_set_ref(api_Digest_mut self, api_array_u8_4 value, std_status *status);
API_MUST_USE api_Digest *api_Digest_new(void);
api_array_u8_4 api_Digest_flipped(const api_Digest *self, api_array_u8_4 mask, std_status *status);
api_array_u8_4 api_Digest_flipped_ref(api_Digest_ref self, api_array_u8_4 mask, std_status *status);
void api_Cursor_free(api_Cursor *self);
void api_Cursor_drop(api_Cursor *self, std_status *status);
static inline api_Cursor_ref api_Cursor_as_ref(const api_Cursor *self) {
	api_Cursor_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Cursor_mut api_Cursor_as_mut(api_Cursor *self) {
	api_Cursor_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
uint64_t api_Cursor_at(const api_Cursor *self, std_status *status);
uint64_t api_Cursor_at_ref(api_Cursor_ref self, std_status *status);
void api_Outer_Inner_u8_free(api_Outer_Inner_u8 *self);
static inline api_Outer_Inner_u8_ref api_Outer_Inner_u8_as_ref(const api_Outer_Inner_u8 *self) {
	api_Outer_Inner_u8_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Outer_Inner_u8_mut api_Outer_Inner_u8_as_mut(api_Outer_Inner_u8 *self) {
	api_Outer_Inner_u8_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Outer_Inner_u8 *api_Outer_Inner_u8_new(uint8_t value);
uint8_t api_Outer_Inner_u8_get(const api_Outer_Inner_u8 *self, std_status *status);
uint8_t api_Outer_Inner_u8_get_ref(api_Outer_Inner_u8_ref self, std_status *status);
void api_Slot_u32_free(api_Slot_u32 *self);
void api_Slot_u32_drop(api_Slot_u32 *self, std_status *status);
static inline api_Slot_u32_ref api_Slot_u32_as_ref(const api_Slot_u32 *self) {
	api_Slot_u32_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Slot_u32_mut api_Slot_u32_as_mut(api_Slot_u32 *self) {
	api_Slot_u32_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
uint32_t api_Slot_u32_value_get(const api_Slot_u32 *self, std_status *status);
uint32_t api_Slot_u32_value_get_ref(api_Slot_u32_ref self, std_status *status);
void api_Slot_u32_value_set(api_Slot_u32 *self, uint32_t value, std_status *status);
void api_Slot_u32_value_set_ref(api_Slot_u32_mut self, uint32_t value, std_status *status);
API_MUST_USE api_Slot_u32 *api_Slot_u32_new(uint32_t value);
void api_Slot_u8_free(api_Slot_u8 *self);
void api_Slot_u8_drop(api_Slot_u8 *self, std_status *status);
static inline api_Slot_u8_ref api_Slot_u8_as_ref(const api_Slot_u8 *self) {
	api_Slot_u8_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Slot_u8_mut api_Slot_u8_as_mut(api_Slot_u8 *self) {
	api_Slot_u8_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
uint8_t api_Slot_u8_value_get(const api_Slot_u8 *self, std_status *status);
uint8_t api_Slot_u8_value_get_ref(api_Slot_u8_ref self, std_status *status);
void api_Slot_u8_value_set(api_Slot_u8 *self, uint8_t value, std_status *status);
void api_Slot_u8_value_set_ref(api_Slot_u8_mut self, uint8_t value, std_status *status);
API_MUST_USE api_Slot_u8 *api_Slot_u8_new(uint8_t value);
uint16_t api_Slot_u8_value(const api_Slot_u8 *self, std_status *status);
uint16_t api_Slot_u8_value_ref(api_Slot_u8_ref self, std_status *status);
void api_Resolving_free(api_Resolving *self);
void api_Resolving_drop(api_Resolving *self, std_status *status);
static inline api_Resolving_ref api_Resolving_as_ref(const api_Resolving *self) {
	api_Resolving_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Resolving_mut api_Resolving_as_mut(api_Resolving *self) {
	api_Resolving_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_tls_Resolver *api_Resolving_0_get(const api_Resolving *self, std_status *status);
API_MUST_USE api_tls_Resolver *api_Resolving_0_get_ref(api_Resolving_ref self, std_status *status);
void api_Resolving_0_set(api_Resolving *self, api_tls_Resolver *value, std_status *status);
void api_Resolving_0_set_ref(api_Resolving_mut self, api_tls_Resolver *value, std_status *status);
API_MUST_USE api_Resolving *api_Resolving_new(std_buf name);
API_MUST_USE api_Resolving *api_Resolving_new_ref(api_str_arg name, std_status *status);
void api_Codecs_free(api_Codecs *self);
void api_Codecs_drop(api_Codecs *self, std_status *status);
static inline api_Codecs_ref api_Codecs_as_ref(const api_Codecs *self) {
	api_Codecs_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Codecs_mut api_Codecs_as_mut(api_Codecs *self) {
	api_Codecs_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Codecs *api_Codecs_default(void);
API_MUST_USE api_vec_tls_Codec api_Codecs_list_get(const api_Codecs *self, std_status *status);
API_MUST_USE api_vec_tls_Codec api_Codecs_list_get_ref(api_Codecs_ref self, std_status *status);
void api_Codecs_list_set(api_Codecs *self, api_vec_tls_Codec value, std_status *status);
void api_Codecs_list_set_ref(api_Codecs_mut self, api_vec_tls_Codec value, std_status *status);
API_MUST_USE api_Codecs *api_Codecs_new(void);
uint32_t api_Codecs_ids(api_Codecs *self, std_status *status);
uint32_t api_Codecs_ids_ref(api_Codecs_mut self, std_status *status);
void api_Der_free(api_Der *self);
static inline api_Der_ref api_Der_as_ref(const api_Der *self) {
	api_Der_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Der_mut api_Der_as_mut(api_Der *self) {
	api_Der_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Der *api_Der_from_slice(std_static_bytes bytes);
bool api_Der_shares(const api_Der *self, const api_Der *other, std_status *status);
bool api_Der_shares_ref(api_Der_ref self, api_Der_ref other, std_status *status);
API_MUST_USE std_buf api_Der_bytes(const api_Der *self, std_status *status);
API_MUST_USE std_buf api_Der_bytes_ref(api_Der_ref self, std_status *status);
void api_Verbosity_free(api_Verbosity *self);
void api_Verbosity_drop(api_Verbosity *self, std_status *status);
static inline api_Verbosity_ref api_Verbosity_as_ref(const api_Verbosity *self) {
	api_Verbosity_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Verbosity_mut api_Verbosity_as_mut(api_Verbosity *self) {
	api_Verbosity_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
api_Level api_Verbosity_level_get(const api_Verbosity *self, std_status *status);
api_Level api_Verbosity_level_get_ref(api_Verbosity_ref self, std_status *status);
void api_Verbosity_level_set(api_Verbosity *self, api_Level value, std_status *status);
void api_Verbosity_level_set_ref(api_Verbosity_mut self, api_Level value, std_status *status);
API_MUST_USE api_Verbosity *api_Verbosity_new(api_Level level);
api_option_Level api_Verbosity_filter(const api_Verbosity *self, std_status *status);
api_option_Level api_Verbosity_filter_ref(api_Verbosity_ref self, std_status *status);
void api_Site_free(api_Site *self);
void api_Site_drop(api_Site *self, std_status *status);
static inline api_Site_ref api_Site_as_ref(const api_Site *self) {
	api_Site_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Site_mut api_Site_as_mut(api_Site *self) {
	api_Site_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Url *api_Site_home_get(const api_Site *self, std_status *status);
api_Url_ref api_Site_home_get_ref(api_Site_ref self, std_status *status);
void api_Site_home_set(api_Site *self, api_Url *value, std_status *status);
void api_Site_home_set_ref(api_Site_mut self, api_Url *value, std_status *status);
API_MUST_USE api_Site *api_Site_new(api_Url *home, std_status *status);
void api_Trail_free(api_Trail *self);
void api_Trail_drop(api_Trail *self, std_status *status);
static inline api_Trail_ref api_Trail_as_ref(const api_Trail *self) {
	api_Trail_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Trail_mut api_Trail_as_mut(api_Trail *self) {
	api_Trail_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Trail *api_Trail_new(api_vec_Point points, api_vec_string names);
API_MUST_USE api_Trail *api_Trail_new_ref(api_slice_Point_arg points, api_slice_string_arg names, std_status *status);
API_MUST_USE api_vec_Point api_Trail_points(const api_Trail *self, std_status *status);
api_slice_Point_ref api_Trail_points_ref(api_Trail_ref self, std_status *status);
API_MUST_USE api_vec_Label api_Trail_labels(const api_Trail *self, std_status *status);
api_slice_Label_ref api_Trail_labels_ref(api_Trail_ref self, std_status *status);
API_MUST_USE api_vec_Point api_Trail_iter(const api_Trail *self, std_status *status);
API_MUST_USE api_vec_Point api_Trail_iter_ref(api_Trail_ref self, std_status *status);
API_MUST_USE api_vec_string api_Trail_names(const api_Trail *self, std_status *status);
API_MUST_USE api_vec_string api_Trail_names_ref(api_Trail_ref self, std_status *status);
API_MUST_USE api_vec_Point api_Trail_beyond(const api_Trail *self, int32_t x, std_status *status);
API_MUST_USE api_vec_Point api_Trail_beyond_ref(api_Trail_ref self, int32_t x, std_status *status);
API_MUST_USE std_buf api_Trail_bytes(const api_Trail *self, std_status *status);
API_MUST_USE std_buf api_Trail_bytes_ref(api_Trail_ref self, std_status *status);
API_MUST_USE api_vec_Label api_Trail_drain(api_Trail *self, std_status *status);
API_MUST_USE api_vec_Label api_Trail_drain_ref(api_Trail_mut self, std_status *status);
void api_Worker_free(api_Worker *self);
static inline api_Worker_ref api_Worker_as_ref(const api_Worker *self) {
	api_Worker_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Worker_mut api_Worker_as_mut(api_Worker *self) {
	api_Worker_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Worker *api_Worker_new(uint32_t id);
uint32_t api_Worker_id(const api_Worker *self, std_status *status);
uint32_t api_Worker_id_ref(api_Worker_ref self, std_status *status);
void api_Handle_free(api_Handle *self);
static inline api_Handle_ref api_Handle_as_ref(const api_Handle *self) {
	api_Handle_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Handle_mut api_Handle_as_mut(api_Handle *self) {
	api_Handle_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Handle *api_Handle_new(uint32_t count);
uint32_t api_Handle_count(const api_Handle *self, std_status *status);
uint32_t api_Handle_count_ref(api_Handle_ref self, std_status *status);
typedef struct api_Handle_later_future api_Handle_later_future;
API_MUST_USE api_Handle_later_future *api_Handle_later(uint32_t count);
API_MUST_USE std_poll api_Handle_later_start(uint32_t count, api_Handle **out, api_Handle_later_future **future);
API_MUST_USE std_poll api_Handle_later_poll(api_Handle_later_future *future, std_waker waker, api_Handle **out);
void api_Handle_later_future_free(api_Handle_later_future *future);
void api_Holder_free(api_Holder *self);
static inline api_Holder_ref api_Holder_as_ref(const api_Holder *self) {
	api_Holder_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Holder_mut api_Holder_as_mut(api_Holder *self) {
	api_Holder_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Holder *api_Holder_new(uint64_t level);
uint64_t api_Holder_level_get(const api_Holder *self, std_status *status);
uint64_t api_Holder_level_get_ref(api_Holder_ref self, std_status *status);
uint64_t api_Holder_doubled(const api_Holder *self, std_status *status);
uint64_t api_Holder_doubled_ref(api_Holder_ref self, std_status *status);
void api_Tag_free(api_Tag *self);
void api_Tag_drop(api_Tag *self, std_status *status);
static inline api_Tag_ref api_Tag_as_ref(const api_Tag *self) {
	api_Tag_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Tag_mut api_Tag_as_mut(api_Tag *self) {
	api_Tag_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Tag *api_Tag_default(void);
API_MUST_USE api_Tag *api_Tag_new(void);
API_MUST_USE std_buf api_Tag_tagged(api_Tag *self, uint32_t n, uint32_t (*f)(void *data), void *f_data, uint32_t *n_out, std_status *status);
std_str_ref api_Tag_tagged_ref(api_Tag_mut self, api_u32_mut n, uint32_t (*f)(void *data), void *f_data, std_status *status);
void api_Shelf_free(api_Shelf *self);
void api_Shelf_drop(api_Shelf *self, std_status *status);
static inline api_Shelf_ref api_Shelf_as_ref(const api_Shelf *self) {
	api_Shelf_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Shelf_mut api_Shelf_as_mut(api_Shelf *self) {
	api_Shelf_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE std_buf api_Shelf_genre_get(const api_Shelf *self, std_status *status);
std_str_ref api_Shelf_genre_get_ref(api_Shelf_ref self, std_status *status);
API_MUST_USE api_Shelf *api_Shelf_new(std_buf label);
API_MUST_USE api_Shelf *api_Shelf_new_ref(api_str_arg label, std_status *status);
void api_Shelf_add(api_Shelf *self, api_Book *book, std_status *status);
void api_Shelf_add_ref(api_Shelf_mut self, api_Book *book, std_status *status);
API_MUST_USE api_Book *api_Shelf_book(const api_Shelf *self, uint32_t at, std_status *status);
api_Book_ref api_Shelf_book_ref(api_Shelf_ref self, uint32_t at, std_status *status);
API_MUST_USE api_Book *api_Shelf_book_mut(api_Shelf *self, uint32_t at, std_status *status);
api_Book_mut api_Shelf_book_mut_ref(api_Shelf_mut self, uint32_t at, std_status *status);
API_MUST_USE std_buf api_Shelf_label(const api_Shelf *self, std_status *status);
std_str_ref api_Shelf_label_ref(api_Shelf_ref self, std_status *status);
API_MUST_USE api_Book *api_Shelf_find(const api_Shelf *self, std_buf title, std_status *status);
api_Book_ref api_Shelf_find_ref(api_Shelf_ref self, api_str_arg title, std_status *status);
API_MUST_USE std_buf api_Shelf_first_title(const api_Shelf *self, std_status *status);
std_str_ref api_Shelf_first_title_ref(api_Shelf_ref self, std_status *status);
API_MUST_USE std_buf api_Shelf_tuck(const api_Shelf *self, api_Leaf *first, api_Leaf *second, std_status *status);
std_str_ref api_Shelf_tuck_ref(api_Shelf_ref self, api_Leaf *first, api_Leaf *second, std_status *status);
API_MUST_USE api_Book *api_Shelf_titled(const api_Shelf *self, std_buf title, std_status *status);
api_Book_ref api_Shelf_titled_ref(api_Shelf_ref self, std_str_ref title, std_status *status);
void api_Scratch_free(api_Scratch *self);
void api_Scratch_drop(api_Scratch *self, std_status *status);
static inline api_Scratch_ref api_Scratch_as_ref(const api_Scratch *self) {
	api_Scratch_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Scratch_mut api_Scratch_as_mut(api_Scratch *self) {
	api_Scratch_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Scratch *api_Scratch_new(std_buf text);
API_MUST_USE api_Scratch *api_Scratch_new_ref(api_str_arg text, std_status *status);
API_MUST_USE std_buf api_Scratch_bytes_mut(api_Scratch *self, std_status *status);
std_bytes_mut api_Scratch_bytes_mut_ref(api_Scratch_mut self, std_status *status);
API_MUST_USE std_buf api_Scratch_text_mut(api_Scratch *self, std_status *status);
std_str_mut api_Scratch_text_mut_ref(api_Scratch_mut self, std_status *status);
void api_Scratch_parts_mut(api_Scratch *self, std_buf *out0, std_buf *out1, std_status *status);
void api_Scratch_parts_mut_ref(api_Scratch_mut self, std_bytes_mut *out0, std_str_mut *out1, std_status *status);
API_MUST_USE std_buf api_Scratch_bytes_past(api_Scratch *self, std_buf mark, std_status *status);
std_bytes_mut api_Scratch_bytes_past_ref(api_Scratch_mut self, std_str_ref mark, std_status *status);
API_MUST_USE std_buf api_Scratch_text_past(api_Scratch *self, std_buf mark, std_status *status);
std_str_mut api_Scratch_text_past_ref(api_Scratch_mut self, std_str_ref mark, std_status *status);
void api_Leaf_free(api_Leaf *self);
void api_Leaf_drop(api_Leaf *self, std_status *status);
static inline api_Leaf_ref api_Leaf_as_ref(const api_Leaf *self) {
	api_Leaf_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Leaf_mut api_Leaf_as_mut(api_Leaf *self) {
	api_Leaf_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Leaf *api_Leaf_new(std_buf name);
API_MUST_USE api_Leaf *api_Leaf_new_ref(api_str_arg name, std_status *status);
void api_Satchel_free(api_Satchel *self);
void api_Satchel_drop(api_Satchel *self, std_status *status);
static inline api_Satchel_ref api_Satchel_as_ref(const api_Satchel *self) {
	api_Satchel_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Satchel_mut api_Satchel_as_mut(api_Satchel *self) {
	api_Satchel_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Book *api_Satchel_book_get(const api_Satchel *self, std_status *status);
API_MUST_USE api_Book *api_Satchel_book_get_ref(api_Satchel_ref self, std_status *status);
void api_Satchel_book_set(api_Satchel *self, api_Book *value, std_status *status);
void api_Satchel_book_set_ref(api_Satchel_mut self, api_Book *value, std_status *status);
API_MUST_USE api_Satchel *api_Satchel_new(api_Book *book, std_status *status);
uint8_t api_Satchel_seed(const api_Satchel *self, std_status *status);
uint8_t api_Satchel_seed_ref(api_Satchel_ref self, std_status *status);
void api_KeyIndex_free(api_KeyIndex *self);
static inline api_KeyIndex_ref api_KeyIndex_as_ref(const api_KeyIndex *self) {
	api_KeyIndex_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_KeyIndex_mut api_KeyIndex_as_mut(api_KeyIndex *self) {
	api_KeyIndex_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_KeyIndex *api_KeyIndex_new(api_vec_Key keys, std_status *status);
bool api_KeyIndex_contains(const api_KeyIndex *self, const api_Key *key, std_status *status);
bool api_KeyIndex_contains_ref(api_KeyIndex_ref self, api_Key_ref key, std_status *status);
void api_Lexicon_free(api_Lexicon *self);
static inline api_Lexicon_ref api_Lexicon_as_ref(const api_Lexicon *self) {
	api_Lexicon_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Lexicon_mut api_Lexicon_as_mut(api_Lexicon *self) {
	api_Lexicon_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Lexicon *api_Lexicon_default(void);
API_MUST_USE api_Lexicon *api_Lexicon_new(void);
API_MUST_USE api_vec_string api_Lexicon_words(const api_Lexicon *self, std_status *status);
API_MUST_USE api_vec_string api_Lexicon_words_ref(api_Lexicon_ref self, std_status *status);
API_MUST_USE api_vec_string api_Lexicon_cows(const api_Lexicon *self, std_status *status);
API_MUST_USE api_vec_string api_Lexicon_cows_ref(api_Lexicon_ref self, std_status *status);
API_MUST_USE api_vec_string api_Lexicon_lent(const api_Lexicon *self, std_status *status);
API_MUST_USE api_vec_string api_Lexicon_lent_ref(api_Lexicon_ref self, std_status *status);
API_MUST_USE api_option_result_string_string api_Lexicon_either(const api_Lexicon *self, uint32_t n, std_status *status);
API_MUST_USE api_option_result_string_string api_Lexicon_either_ref(api_Lexicon_ref self, uint32_t n, std_status *status);
API_MUST_USE std_buf api_Lexicon_last(const api_Lexicon *self, std_status *status);
API_MUST_USE std_buf api_Lexicon_last_ref(api_Lexicon_ref self, std_status *status);
API_MUST_USE std_buf api_Lexicon_boxed(const api_Lexicon *self, std_status *status);
API_MUST_USE std_buf api_Lexicon_boxed_ref(api_Lexicon_ref self, std_status *status);
API_MUST_USE api_vec_bytes api_Lexicon_bytes(const api_Lexicon *self, std_status *status);
API_MUST_USE api_vec_bytes api_Lexicon_bytes_ref(api_Lexicon_ref self, std_status *status);
API_MUST_USE api_vec_tuple_string_string api_Lexicon_pairs(const api_Lexicon *self, std_status *status);
API_MUST_USE api_vec_tuple_string_string api_Lexicon_pairs_ref(api_Lexicon_ref self, std_status *status);
void api_Counter_free(api_Counter *self);
void api_Counter_drop(api_Counter *self, std_status *status);
static inline api_Counter_ref api_Counter_as_ref(const api_Counter *self) {
	api_Counter_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Counter_mut api_Counter_as_mut(api_Counter *self) {
	api_Counter_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Counter *api_Counter_clone(const api_Counter *self, std_status *status);
API_MUST_USE std_buf api_Counter_debug(const api_Counter *self, std_status *status);
API_MUST_USE api_Counter *api_Counter_clone_ref(api_Counter_ref self, std_status *status);
API_MUST_USE std_buf api_Counter_debug_ref(api_Counter_ref self, std_status *status);
API_MUST_USE api_Counter *api_Counter_default(void);
API_MUST_USE api_Counter *api_Counter_new(std_buf name, uint64_t start);
API_MUST_USE api_Counter *api_Counter_new_ref(api_str_arg name, uint64_t start, std_status *status);
uint64_t api_Counter_get(const api_Counter *self, std_status *status);
uint64_t api_Counter_get_ref(api_Counter_ref self, std_status *status);
uint64_t api_Counter_offset(const api_Counter *self, uint64_t handle, uint64_t h, std_status *status);
uint64_t api_Counter_offset_ref(api_Counter_ref self, uint64_t handle, uint64_t h, std_status *status);
uint64_t api_Counter_into_sum(api_Counter *self, uint64_t close, std_status *status);
API_MUST_USE std_buf api_Counter_name(const api_Counter *self, std_status *status);
std_str_ref api_Counter_name_ref(api_Counter_ref self, std_status *status);
API_MUST_USE bool api_Counter_add(api_Counter *self, uint64_t n, uint64_t *out, api_Error *err, std_status *status);
API_MUST_USE bool api_Counter_add_ref(api_Counter_mut self, uint64_t n, uint64_t *out, api_Error *err, std_status *status);
API_MUST_USE bool api_Counter_sub(api_Counter *self, uint64_t n, uint64_t *out, api_Error *err, std_status *status);
API_MUST_USE bool api_Counter_sub_ref(api_Counter_mut self, uint64_t n, uint64_t *out, api_Error *err, std_status *status);
bool api_Counter_edited(const api_Counter *self, std_status *status);
bool api_Counter_edited_ref(api_Counter_ref self, std_status *status);
uint64_t api_Counter_plus(const api_Counter *self, const api_Counter *other, std_status *status);
uint64_t api_Counter_plus_ref(api_Counter_ref self, const api_Counter *other, std_status *status);
uint64_t api_Counter_clamped(const api_Counter *self, const api_Counter *low, const api_Counter *high, std_status *status);
uint64_t api_Counter_clamped_ref(api_Counter_ref self, const api_Counter *low, const api_Counter *high, std_status *status);
typedef struct api_Counter_plus_later_future api_Counter_plus_later_future;
API_MUST_USE api_Counter_plus_later_future *api_Counter_plus_later(const api_Counter *self, const api_Counter *other, std_status *status);
API_MUST_USE std_poll api_Counter_plus_later_start(const api_Counter *self, const api_Counter *other, uint64_t *out, api_Counter_plus_later_future **future, std_status *status);
API_MUST_USE std_poll api_Counter_plus_later_poll(api_Counter_plus_later_future *future, std_waker waker, uint64_t *out);
void api_Counter_plus_later_future_free(api_Counter_plus_later_future *future);
API_MUST_USE api_Counter_plus_later_future *api_Counter_plus_later_ref(api_Counter_ref self, const api_Counter *other, std_status *status);
API_MUST_USE std_poll api_Counter_plus_later_start_ref(api_Counter_ref self, const api_Counter *other, uint64_t *out, api_Counter_plus_later_future **future, std_status *status);
bool api_Counter_add_to(const api_Counter *self, api_Counter *other, std_status *status);
bool api_Counter_add_to_ref(api_Counter_ref self, api_Counter *other, std_status *status);
API_MUST_USE api_Label api_Counter_into_label(api_Counter *self, api_option_Point at, std_status *status);
void api_Counter_rename(api_Counter *self, std_buf name, std_status *status);
void api_Counter_rename_ref(api_Counter_mut self, std_buf name, std_status *status);
void api_Counter_split(api_Counter *self, uint64_t at, api_Counter **out0, api_Counter **out1, std_status *status);
void api_Counter_halves(api_Counter *self, api_Counter **out0, api_vec_u32 *out1, std_status *status);
void api_Counter_halves_listed(api_Counter *self, api_Counter **out0, api_vec_u32 *out1, std_status *status);
bool api_Counter_is(const api_Counter *self, std_buf name, std_status *status);
bool api_Counter_is_ref(api_Counter_ref self, api_str_arg name, std_status *status);
API_MUST_USE api_Counter *api_Counter_seeded_Point(std_buf name, api_Point from);
API_MUST_USE api_Counter *api_Counter_seeded_Point_ref(api_str_arg name, api_Point from, std_status *status);
API_MUST_USE api_Counter *api_Counter_seeded_Counter(std_buf name, const api_Counter *from, std_status *status);
API_MUST_USE api_Counter *api_Counter_seeded_Counter_ref(api_str_arg name, api_Counter_ref from, std_status *status);
API_MUST_USE api_Counter *api_Counter_seeded_Size(std_buf name, api_Size from);
API_MUST_USE api_Counter *api_Counter_seeded_Size_ref(api_str_arg name, api_Size from, std_status *status);
API_MUST_USE api_Counter *api_Counter_seeded_Wrap_u32(std_buf name, api_Wrap_u32 from);
API_MUST_USE api_Counter *api_Counter_seeded_Wrap_u32_ref(api_str_arg name, api_Wrap_u32 from, std_status *status);
API_MUST_USE api_Counter *api_Counter_seeded_polar_Point(std_buf name, api_polar_Point from);
API_MUST_USE api_Counter *api_Counter_seeded_polar_Point_ref(api_str_arg name, api_polar_Point from, std_status *status);
void api_Meter_free(api_Meter *self);
void api_Meter_drop(api_Meter *self, std_status *status);
static inline api_Meter_ref api_Meter_as_ref(const api_Meter *self) {
	api_Meter_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Meter_mut api_Meter_as_mut(api_Meter *self) {
	api_Meter_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Meter *api_Meter_default(void);
uint64_t api_Meter_add(const api_Meter *self, uint64_t n, std_status *status);
uint64_t api_Meter_add_ref(api_Meter_ref self, uint64_t n, std_status *status);
uint64_t api_Meter_count(const api_Meter *self, std_status *status);
uint64_t api_Meter_count_ref(api_Meter_ref self, std_status *status);
typedef struct api_Meter_sum_later_future api_Meter_sum_later_future;
API_MUST_USE api_Meter_sum_later_future *api_Meter_sum_later(const api_Meter *self, const api_Meter *other, std_status *status);
API_MUST_USE std_poll api_Meter_sum_later_start(const api_Meter *self, const api_Meter *other, uint64_t *out, api_Meter_sum_later_future **future, std_status *status);
API_MUST_USE std_poll api_Meter_sum_later_poll(api_Meter_sum_later_future *future, std_waker waker, uint64_t *out);
void api_Meter_sum_later_future_free(api_Meter_sum_later_future *future);
API_MUST_USE api_Meter_sum_later_future *api_Meter_sum_later_ref(api_Meter_ref self, api_Meter_ref other, std_status *status);
API_MUST_USE std_poll api_Meter_sum_later_start_ref(api_Meter_ref self, api_Meter_ref other, uint64_t *out, api_Meter_sum_later_future **future, std_status *status);
void api_Meter_reset(api_Meter *self, std_status *status);
void api_Meter_reset_ref(api_Meter_mut self, std_status *status);
void api_Meters_free(api_Meters *self);
void api_Meters_drop(api_Meters *self, std_status *status);
static inline api_Meters_ref api_Meters_as_ref(const api_Meters *self) {
	api_Meters_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Meters_mut api_Meters_as_mut(api_Meters *self) {
	api_Meters_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Meters *api_Meters_default(void);
API_MUST_USE api_Meter *api_Meters_last_get(const api_Meters *self, std_status *status);
api_Meter_ref api_Meters_last_get_ref(api_Meters_ref self, std_status *status);
void api_Meters_last_set(api_Meters *self, api_Meter *value, std_status *status);
void api_Meters_last_set_ref(api_Meters_mut self, api_Meter *value, std_status *status);
API_MUST_USE api_Meter *api_Meters_spare_get(const api_Meters *self, std_status *status);
api_Meter_ref api_Meters_spare_get_ref(api_Meters_ref self, std_status *status);
void api_Meters_spare_set(api_Meters *self, api_Meter *value, std_status *status);
void api_Meters_spare_set_ref(api_Meters_mut self, api_Meter *value, std_status *status);
API_MUST_USE api_Meters *api_Meters_new(void);
API_MUST_USE api_Meter *api_Meters_first(const api_Meters *self, std_status *status);
api_Meter_ref api_Meters_first_ref(api_Meters_ref self, std_status *status);
void api_Meters_clear(api_Meters *self, std_status *status);
void api_Meters_clear_ref(api_Meters_mut self, std_status *status);
void api_Registry_free(api_Registry *self);
void api_Registry_drop(api_Registry *self, std_status *status);
static inline api_Registry_ref api_Registry_as_ref(const api_Registry *self) {
	api_Registry_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Registry_mut api_Registry_as_mut(api_Registry *self) {
	api_Registry_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Registry *api_Registry_default(void);
API_MUST_USE api_Counter *api_Registry_first_get(const api_Registry *self, std_status *status);
api_Counter_ref api_Registry_first_get_ref(api_Registry_ref self, std_status *status);
void api_Registry_first_set(api_Registry *self, api_Counter *value, std_status *status);
void api_Registry_first_set_ref(api_Registry_mut self, api_Counter *value, std_status *status);
API_MUST_USE api_Registry *api_Registry_new(api_Counter *first, std_status *status);
API_MUST_USE api_Counter *api_Registry_last(const api_Registry *self, std_status *status);
api_Counter_ref api_Registry_last_ref(api_Registry_ref self, std_status *status);
void api_Registry_push(api_Registry *self, api_Counter *counter, std_status *status);
void api_Registry_push_ref(api_Registry_mut self, api_Counter *counter, std_status *status);
bool api_Registry_edit(api_Registry *self, bool (*edit)(void *data, api_Counter *), void *edit_data, std_status *status);
bool api_Registry_edit_ref(api_Registry_mut self, bool (*edit)(void *data, api_Counter *), void *edit_data, std_status *status);
void api_Ledger_free(api_Ledger *self);
void api_Ledger_drop(api_Ledger *self, std_status *status);
static inline api_Ledger_ref api_Ledger_as_ref(const api_Ledger *self) {
	api_Ledger_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Ledger_mut api_Ledger_as_mut(api_Ledger *self) {
	api_Ledger_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Ledger *api_Ledger_default(void);
API_MUST_USE api_Ledger *api_Ledger_new(void);
API_MUST_USE bool api_Ledger_edit(api_Ledger *self, api_Draft **out, api_Error *err, std_status *status);
API_MUST_USE bool api_Ledger_edit_homed(api_Ledger *self, api_Draft **out, api_Error *err, std_status *status);
uint32_t api_Ledger_published(const api_Ledger *self, std_status *status);
uint32_t api_Ledger_published_ref(api_Ledger_ref self, std_status *status);
API_MUST_USE std_buf api_Ledger_title(const api_Ledger *self, std_status *status);
API_MUST_USE std_buf api_Ledger_title_ref(api_Ledger_ref self, std_status *status);
void api_Ledger_seal(api_Ledger *self, std_status *status);
void api_Ledger_seal_ref(api_Ledger_mut self, std_status *status);
API_MUST_USE api_Receipt *api_Ledger_receipt(api_Ledger *self, std_status *status);
API_MUST_USE api_Receipt *api_Ledger_noted(api_Ledger *self, std_status *status);
API_MUST_USE api_Filed_Receipt *api_Ledger_file_Receipt(api_Ledger *self, api_Receipt *item, std_status *status);
API_MUST_USE api_Tab *api_Ledger_tab(api_Ledger *self, std_status *status);
API_MUST_USE api_Slip *api_Ledger_slip(api_Ledger *self, std_status *status);
API_MUST_USE api_Slip *api_Ledger_slip_homed(api_Ledger *self, std_status *status);
void api_Slip_free(api_Slip *self);
void api_Slip_drop(api_Slip *self, std_status *status);
API_MUST_USE api_Slip *api_Slip_clone(const api_Slip *self, std_status *status);
API_MUST_USE api_Receipt *api_Slip_receipt_get(const api_Slip *self, std_status *status);
void api_Slip_receipt_set(api_Slip *self, api_Receipt *value, std_status *status);
API_MUST_USE api_Receipt *api_Slip_global_get(const api_Slip *self, std_status *status);
void api_Slip_global_set(api_Slip *self, api_Receipt *value, std_status *status);
uint32_t api_Slip_count(const api_Slip *self, std_status *status);
void api_Sheet_free(api_Sheet *self);
void api_Sheet_drop(api_Sheet *self, std_status *status);
static inline api_Sheet_ref api_Sheet_as_ref(const api_Sheet *self) {
	api_Sheet_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Sheet_mut api_Sheet_as_mut(api_Sheet *self) {
	api_Sheet_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Sheet *api_Sheet_clone(const api_Sheet *self, std_status *status);
API_MUST_USE std_buf api_Sheet_debug(const api_Sheet *self, std_status *status);
API_MUST_USE api_Sheet *api_Sheet_clone_ref(api_Sheet_ref self, std_status *status);
API_MUST_USE std_buf api_Sheet_debug_ref(api_Sheet_ref self, std_status *status);
API_MUST_USE api_Sheet *api_Sheet_default(void);
API_MUST_USE std_buf api_Sheet_title_get(const api_Sheet *self, std_status *status);
api_string_ref api_Sheet_title_get_ref(api_Sheet_ref self, std_status *status);
void api_Sheet_title_set(api_Sheet *self, std_buf value, std_status *status);
void api_Sheet_title_set_ref(api_Sheet_mut self, std_buf value, std_status *status);
API_MUST_USE api_Sheet *api_Sheet_new(void);
uint32_t api_Sheet_lines(const api_Sheet *self, std_status *status);
uint32_t api_Sheet_lines_ref(api_Sheet_ref self, std_status *status);
void api_Sheet_write(api_Sheet *self, std_buf line, std_status *status);
void api_Sheet_write_ref(api_Sheet_mut self, api_str_arg line, std_status *status);
API_MUST_USE std_buf api_Sheet_describe(const api_Sheet *self, std_status *status);
API_MUST_USE std_buf api_Sheet_describe_ref(api_Sheet_ref self, std_status *status);
void api_Name_free(api_Name *self);
void api_Name_drop(api_Name *self, std_status *status);
static inline api_Name_ref api_Name_as_ref(const api_Name *self) {
	api_Name_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Name_mut api_Name_as_mut(api_Name *self) {
	api_Name_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Name *api_Name_clone(const api_Name *self, std_status *status);
bool api_Name_eq(const api_Name *a, const api_Name *b, std_status *status);
API_MUST_USE std_buf api_Name_debug(const api_Name *self, std_status *status);
API_MUST_USE api_Name *api_Name_clone_ref(api_Name_ref self, std_status *status);
bool api_Name_eq_ref(api_Name_ref a, api_Name_ref b, std_status *status);
API_MUST_USE std_buf api_Name_debug_ref(api_Name_ref self, std_status *status);
API_MUST_USE api_Name *api_Name_owned(std_buf text);
API_MUST_USE std_buf api_Name_as_str(const api_Name *self, std_status *status);
std_str_ref api_Name_as_str_ref(api_Name_ref self, std_status *status);
API_MUST_USE api_Name *api_Name_join(const api_Name *self, const api_Name *other, std_status *status);
API_MUST_USE api_Name *api_Name_join_ref(api_Name_ref self, api_Name_ref other, std_status *status);
API_MUST_USE api_Name *api_Name_borrowed(std_static_str text);
bool api_Name_shares(const api_Name *self, const api_Name *other, std_status *status);
bool api_Name_shares_ref(api_Name_ref self, api_Name_ref other, std_status *status);
void api_Name_rename(api_Name *self, std_buf text, std_status *status);
void api_Name_rename_ref(api_Name_mut self, std_buf text, std_status *status);
void api_Channel_free(api_Channel *self);
void api_Channel_drop(api_Channel *self, std_status *status);
static inline api_Channel_ref api_Channel_as_ref(const api_Channel *self) {
	api_Channel_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Channel_mut api_Channel_as_mut(api_Channel *self) {
	api_Channel_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Channel *api_Channel_clone(const api_Channel *self, std_status *status);
API_MUST_USE api_Channel *api_Channel_clone_ref(api_Channel_ref self, std_status *status);
API_MUST_USE api_Channel *api_Channel_default(void);
API_MUST_USE api_Channel *api_Channel_new(void);
void api_Channel_clear(api_Channel *self, std_status *status);
void api_Channel_clear_ref(api_Channel_mut self, std_status *status);
void api_Channel_send(const api_Channel *self, std_buf payload, std_status *status);
void api_Channel_send_ref(api_Channel_ref self, std_buf payload, std_status *status);
typedef struct api_Channel_recv_future api_Channel_recv_future;
API_MUST_USE api_Channel_recv_future *api_Channel_recv(const api_Channel *self, std_status *status);
API_MUST_USE std_poll api_Channel_recv_start(const api_Channel *self, std_buf *out, api_Channel_recv_future **future, std_status *status);
API_MUST_USE std_poll api_Channel_recv_poll(api_Channel_recv_future *future, std_waker waker, std_buf *out);
void api_Channel_recv_future_free(api_Channel_recv_future *future);
API_MUST_USE api_Channel_recv_future *api_Channel_recv_ref(api_Channel_ref self, std_status *status);
API_MUST_USE std_poll api_Channel_recv_start_ref(api_Channel_ref self, std_buf *out, api_Channel_recv_future **future, std_status *status);
void api_Channel_notify(const api_Channel *self, std_waker waker_, std_status *status);
void api_Channel_notify_ref(api_Channel_ref self, std_waker waker_, std_status *status);
typedef struct api_Channel_send_later_future api_Channel_send_later_future;
API_MUST_USE api_Channel_send_later_future *api_Channel_send_later(const api_Channel *self, std_buf payload, std_status *status);
API_MUST_USE std_poll api_Channel_send_later_start(const api_Channel *self, std_buf payload, api_Channel_send_later_future **future, std_status *status);
API_MUST_USE std_poll api_Channel_send_later_poll(api_Channel_send_later_future *future, std_waker waker);
void api_Channel_send_later_future_free(api_Channel_send_later_future *future);
API_MUST_USE api_Channel_send_later_future *api_Channel_send_later_ref(api_Channel_ref self, std_buf payload, std_status *status);
API_MUST_USE std_poll api_Channel_send_later_start_ref(api_Channel_ref self, std_buf payload, api_Channel_send_later_future **future, std_status *status);
typedef struct api_Channel_tagged_future api_Channel_tagged_future;
API_MUST_USE api_Channel_tagged_future *api_Channel_tagged(const api_Channel *self, std_buf tag, std_status *status);
API_MUST_USE std_poll api_Channel_tagged_start(const api_Channel *self, std_buf tag, std_buf *out, api_Channel_tagged_future **future, std_status *status);
API_MUST_USE std_poll api_Channel_tagged_poll(api_Channel_tagged_future *future, std_waker waker, std_buf *out);
void api_Channel_tagged_future_free(api_Channel_tagged_future *future);
API_MUST_USE api_Channel_tagged_future *api_Channel_tagged_ref(api_Channel_ref self, std_str_ref tag, std_status *status);
API_MUST_USE std_poll api_Channel_tagged_start_ref(api_Channel_ref self, std_str_ref tag, std_buf *out, api_Channel_tagged_future **future, std_status *status);
typedef struct api_Channel_itemized_future api_Channel_itemized_future;
API_MUST_USE api_Channel_itemized_future *api_Channel_itemized(const api_Channel *self, api_vec_u32 items, std_status *status);
API_MUST_USE std_poll api_Channel_itemized_start(const api_Channel *self, api_vec_u32 items, size_t *out, api_Channel_itemized_future **future, std_status *status);
API_MUST_USE std_poll api_Channel_itemized_poll(api_Channel_itemized_future *future, std_waker waker, size_t *out);
void api_Channel_itemized_future_free(api_Channel_itemized_future *future);
API_MUST_USE api_Channel_itemized_future *api_Channel_itemized_ref(api_Channel_ref self, api_vec_u32 items, std_status *status);
API_MUST_USE std_poll api_Channel_itemized_start_ref(api_Channel_ref self, api_vec_u32 items, size_t *out, api_Channel_itemized_future **future, std_status *status);
typedef struct api_Channel_poll_take_future api_Channel_poll_take_future;
API_MUST_USE api_Channel_poll_take_future *api_Channel_poll_take(const api_Channel *self, std_status *status);
API_MUST_USE std_poll api_Channel_poll_take_start(const api_Channel *self, std_buf *out, api_Channel_poll_take_future **future, std_status *status);
API_MUST_USE std_poll api_Channel_poll_take_poll(api_Channel_poll_take_future *future, std_waker waker, std_buf *out);
void api_Channel_poll_take_future_free(api_Channel_poll_take_future *future);
API_MUST_USE api_Channel_poll_take_future *api_Channel_poll_take_ref(api_Channel_ref self, std_status *status);
API_MUST_USE std_poll api_Channel_poll_take_start_ref(api_Channel_ref self, std_buf *out, api_Channel_poll_take_future **future, std_status *status);
typedef struct api_Channel_poll_measure_future api_Channel_poll_measure_future;
API_MUST_USE api_Channel_poll_measure_future *api_Channel_poll_measure(api_Channel *self, size_t extra, std_status *status);
API_MUST_USE std_poll api_Channel_poll_measure_start(api_Channel *self, size_t extra, size_t *out, api_Error *err, api_Channel_poll_measure_future **future, std_status *status);
API_MUST_USE std_poll api_Channel_poll_measure_poll(api_Channel_poll_measure_future *future, std_waker waker, size_t *out, api_Error *err);
void api_Channel_poll_measure_future_free(api_Channel_poll_measure_future *future);
API_MUST_USE api_Channel_poll_measure_future *api_Channel_poll_measure_ref(api_Channel_mut self, size_t extra, std_status *status);
API_MUST_USE std_poll api_Channel_poll_measure_start_ref(api_Channel_mut self, size_t extra, size_t *out, api_Error *err, api_Channel_poll_measure_future **future, std_status *status);
void api_Channel_listen(const api_Channel *self, std_waker cx, std_status *status);
void api_Channel_listen_ref(api_Channel_ref self, std_waker cx, std_status *status);
typedef struct api_Channel_recv_sized_future api_Channel_recv_sized_future;
API_MUST_USE api_Channel_recv_sized_future *api_Channel_recv_sized(const api_Channel *self, std_status *status);
API_MUST_USE std_poll api_Channel_recv_sized_start(const api_Channel *self, std_buf *out0, size_t *out1, api_Channel_recv_sized_future **future, std_status *status);
API_MUST_USE std_poll api_Channel_recv_sized_poll(api_Channel_recv_sized_future *future, std_waker waker, std_buf *out0, size_t *out1);
void api_Channel_recv_sized_future_free(api_Channel_recv_sized_future *future);
API_MUST_USE api_Channel_recv_sized_future *api_Channel_recv_sized_ref(api_Channel_ref self, std_status *status);
API_MUST_USE std_poll api_Channel_recv_sized_start_ref(api_Channel_ref self, std_buf *out0, size_t *out1, api_Channel_recv_sized_future **future, std_status *status);
typedef struct api_Channel_recv_nonempty_future api_Channel_recv_nonempty_future;
API_MUST_USE api_Channel_recv_nonempty_future *api_Channel_recv_nonempty(const api_Channel *self, std_status *status);
API_MUST_USE std_poll api_Channel_recv_nonempty_start(const api_Channel *self, std_buf *out, api_Error *err, api_Channel_recv_nonempty_future **future, std_status *status);
API_MUST_USE std_poll api_Channel_recv_nonempty_poll(api_Channel_recv_nonempty_future *future, std_waker waker, std_buf *out, api_Error *err);
void api_Channel_recv_nonempty_future_free(api_Channel_recv_nonempty_future *future);
API_MUST_USE api_Channel_recv_nonempty_future *api_Channel_recv_nonempty_ref(api_Channel_ref self, std_status *status);
API_MUST_USE std_poll api_Channel_recv_nonempty_start_ref(api_Channel_ref self, std_buf *out, api_Error *err, api_Channel_recv_nonempty_future **future, std_status *status);
API_MUST_USE api_Feed *api_Channel_feed(const api_Channel *self, std_status *status);
API_MUST_USE api_Feed *api_Channel_feed_ref(api_Channel_ref self, std_status *status);
void api_Channel_send_from_thread(const api_Channel *self, std_buf payload, std_status *status);
void api_Channel_send_from_thread_ref(api_Channel_ref self, std_buf payload, std_status *status);
void api_Gap_free(api_Gap *self);
bool api_Gap_borrowed(const api_Gap *self);
API_MUST_USE api_Gap *api_Gap_clone(const api_Gap *self, std_status *status);
bool api_Gap_eq(const api_Gap *a, const api_Gap *b, std_status *status);
API_MUST_USE std_buf api_Gap_debug(const api_Gap *self, std_status *status);
API_MUST_USE api_Gap *api_Gap_new(uint64_t wide, uint8_t narrow);
uint64_t api_Gap_sum(const api_Gap *self, std_status *status);
void api_Berth_free(api_Berth *self);
bool api_Berth_borrowed(const api_Berth *self);
API_MUST_USE api_Berth *api_Berth_clone(const api_Berth *self, std_status *status);
API_MUST_USE std_buf api_Berth_debug(const api_Berth *self, std_status *status);
API_MUST_USE api_Berth *api_Berth_new(api_option_u32 at);
api_option_u32 api_Berth_at(const api_Berth *self, std_status *status);
void api_Mark_free(api_Mark *self);
void api_Mark_drop(api_Mark *self, std_status *status);
API_MUST_USE api_Mark *api_Mark_clone(const api_Mark *self, std_status *status);
bool api_Mark_eq(const api_Mark *a, const api_Mark *b, std_status *status);
API_MUST_USE std_buf api_Mark_debug(const api_Mark *self, std_status *status);
API_MUST_USE api_Mark *api_Mark_of(uint64_t count);
uint64_t api_Mark_count(const api_Mark *self, std_status *status);
void api_Mark_add(api_Mark *self, uint64_t by, std_status *status);
void api_Hasp_free(api_Hasp *self);
void api_Hasp_drop(api_Hasp *self, std_status *status);
static inline api_Hasp_ref api_Hasp_as_ref(const api_Hasp *self) {
	api_Hasp_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Hasp_mut api_Hasp_as_mut(api_Hasp *self) {
	api_Hasp_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Hasp *api_Hasp_default(void);
bool api_Hasp_set(const api_Hasp *self, std_status *status);
bool api_Hasp_set_ref(api_Hasp_ref self, std_status *status);
void api_Message_free(api_Message *self);
void api_Message_drop(api_Message *self, std_status *status);
static inline api_Message_ref api_Message_as_ref(const api_Message *self) {
	api_Message_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Message_mut api_Message_as_mut(api_Message *self) {
	api_Message_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Message *api_Message_clone(const api_Message *self, std_status *status);
API_MUST_USE std_buf api_Message_debug(const api_Message *self, std_status *status);
API_MUST_USE api_Message *api_Message_clone_ref(api_Message_ref self, std_status *status);
API_MUST_USE std_buf api_Message_debug_ref(api_Message_ref self, std_status *status);
api_option_Stamp api_Message_stamp_get(const api_Message *self, std_status *status);
api_option_Stamp api_Message_stamp_get_ref(api_Message_ref self, std_status *status);
void api_Message_stamp_set(api_Message *self, api_option_Stamp value, std_status *status);
void api_Message_stamp_set_ref(api_Message_mut self, api_option_Stamp value, std_status *status);
API_MUST_USE std_buf api_Message_payload_get(const api_Message *self, std_status *status);
std_bytes_ref api_Message_payload_get_ref(api_Message_ref self, std_status *status);
void api_Message_payload_set(api_Message *self, std_buf value, std_status *status);
void api_Message_payload_set_ref(api_Message_mut self, std_buf value, std_status *status);
API_MUST_USE api_Message *api_Message_new(api_option_Stamp stamp, std_buf payload);
bool api_Message_sent(const api_Message *self, std_status *status);
bool api_Message_sent_ref(api_Message_ref self, std_status *status);
void api_Node_free(api_Node *self);
void api_Node_drop(api_Node *self, std_status *status);
static inline api_Node_ref api_Node_as_ref(const api_Node *self) {
	api_Node_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Node_mut api_Node_as_mut(api_Node *self) {
	api_Node_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE std_buf api_Node_debug(const api_Node *self, std_status *status);
API_MUST_USE std_buf api_Node_debug_ref(api_Node_ref self, std_status *status);
uint64_t api_Node_value_get(const api_Node *self, std_status *status);
uint64_t api_Node_value_get_ref(api_Node_ref self, std_status *status);
void api_Node_value_set(api_Node *self, uint64_t value, std_status *status);
void api_Node_value_set_ref(api_Node_mut self, uint64_t value, std_status *status);
API_MUST_USE api_Node *api_Node_next_get(const api_Node *self, std_status *status);
api_Node_ref api_Node_next_get_ref(api_Node_ref self, std_status *status);
void api_Node_next_set(api_Node *self, api_Node *value, std_status *status);
void api_Node_next_set_ref(api_Node_mut self, api_Node *value, std_status *status);
API_MUST_USE api_Node *api_Node_new(uint64_t value, api_Node *next, std_status *status);
void api_Node_push(api_Node *self, uint64_t value, std_status *status);
void api_Node_push_ref(api_Node_mut self, uint64_t value, std_status *status);
uint64_t api_Node_sum(const api_Node *self, std_status *status);
uint64_t api_Node_sum_ref(api_Node_ref self, std_status *status);
void api_Tally_free(api_Tally *self);
void api_Tally_drop(api_Tally *self, std_status *status);
static inline api_Tally_ref api_Tally_as_ref(const api_Tally *self) {
	api_Tally_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Tally_mut api_Tally_as_mut(api_Tally *self) {
	api_Tally_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
bool api_Tally_eq(const api_Tally *a, const api_Tally *b, std_status *status);
API_MUST_USE std_buf api_Tally_debug(const api_Tally *self, std_status *status);
bool api_Tally_eq_ref(api_Tally_ref a, api_Tally_ref b, std_status *status);
API_MUST_USE std_buf api_Tally_debug_ref(api_Tally_ref self, std_status *status);
API_MUST_USE api_Tally *api_Tally_default(void);
API_MUST_USE api_Tally *api_Tally_new(void);
uint32_t api_Tally_bump(const api_Tally *self, std_status *status);
uint32_t api_Tally_bump_ref(api_Tally_ref self, std_status *status);
typedef struct api_Tally_bump_later_future api_Tally_bump_later_future;
API_MUST_USE api_Tally_bump_later_future *api_Tally_bump_later(const api_Tally *self, std_status *status);
API_MUST_USE std_poll api_Tally_bump_later_start(const api_Tally *self, uint32_t *out, api_Tally_bump_later_future **future, std_status *status);
API_MUST_USE std_poll api_Tally_bump_later_poll(api_Tally_bump_later_future *future, std_waker waker, uint32_t *out, std_status *status);
void api_Tally_bump_later_future_free(api_Tally_bump_later_future *future);
API_MUST_USE api_Tally_bump_later_future *api_Tally_bump_later_homed(const api_Tally *self, std_status *status);
API_MUST_USE std_poll api_Tally_bump_later_start_homed(const api_Tally *self, uint32_t *out, api_Tally_bump_later_future **future, std_status *status);
uint32_t api_Tally_hold_dropping(const api_Tally *self, api_Log log, const api_Barrier *barrier, std_status *status);
uint32_t api_Tally_hold_dropping_ref(api_Tally_ref self, api_Log log, api_Barrier_ref barrier, std_status *status);
void api_Tallies_free(api_Tallies *self);
void api_Tallies_drop(api_Tallies *self, std_status *status);
static inline api_Tallies_ref api_Tallies_as_ref(const api_Tallies *self) {
	api_Tallies_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Tallies_mut api_Tallies_as_mut(api_Tallies *self) {
	api_Tallies_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Tallies *api_Tallies_default(void);
API_MUST_USE api_Tallies *api_Tallies_new(void);
API_MUST_USE api_Tally *api_Tallies_first(const api_Tallies *self, std_status *status);
api_Tally_ref api_Tallies_first_ref(api_Tallies_ref self, std_status *status);
API_MUST_USE api_Meters *api_Tallies_meters(const api_Tallies *self, std_status *status);
api_Meters_ref api_Tallies_meters_ref(api_Tallies_ref self, std_status *status);
void api_Local_free(api_Local *self);
void api_Local_drop(api_Local *self, std_status *status);
static inline api_Local_ref api_Local_as_ref(const api_Local *self) {
	api_Local_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Local_mut api_Local_as_mut(api_Local *self) {
	api_Local_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Local *api_Local_clone(const api_Local *self, std_status *status);
bool api_Local_eq(const api_Local *a, const api_Local *b, std_status *status);
uint64_t api_Local_hash(const api_Local *self, std_status *status);
API_MUST_USE api_Local *api_Local_clone_ref(api_Local_ref self, std_status *status);
API_MUST_USE api_Local *api_Local_clone_ref_homed(api_Local_ref self, std_status *status);
bool api_Local_eq_ref(api_Local_ref a, api_Local_ref b, std_status *status);
bool api_Local_eq_ref_homed(api_Local_ref a, api_Local_ref b, std_status *status);
uint64_t api_Local_hash_ref(api_Local_ref self, std_status *status);
uint64_t api_Local_hash_ref_homed(api_Local_ref self, std_status *status);
API_MUST_USE api_Local *api_Local_default(void);
API_MUST_USE api_Local *api_Local_default_homed(void);
API_MUST_USE api_Local *api_Local_view(const api_Local *self, std_status *status);
api_Local_ref api_Local_view_ref(api_Local_ref self, std_status *status);
api_Local_ref api_Local_view_ref_homed(api_Local_ref self, std_status *status);
API_MUST_USE api_Local *api_Local_view_mut(api_Local *self, std_status *status);
api_Local_mut api_Local_view_mut_ref(api_Local_mut self, std_status *status);
api_Local_mut api_Local_view_mut_ref_homed(api_Local_mut self, std_status *status);
API_MUST_USE api_Local *api_Local_new(void);
API_MUST_USE api_Local *api_Local_new_homed(void);
uint32_t api_Local_bump(const api_Local *self, std_status *status);
uint32_t api_Local_bump_ref(api_Local_ref self, std_status *status);
uint32_t api_Local_bump_ref_homed(api_Local_ref self, std_status *status);
API_MUST_USE api_Local *api_Local_share(const api_Local *self, std_status *status);
API_MUST_USE api_Local *api_Local_share_ref(api_Local_ref self, std_status *status);
API_MUST_USE api_Local *api_Local_share_ref_homed(api_Local_ref self, std_status *status);
typedef struct api_Local_later_future api_Local_later_future;
API_MUST_USE api_Local_later_future *api_Local_later(const api_Local *self, std_status *status);
API_MUST_USE std_poll api_Local_later_start(const api_Local *self, uint32_t *out, api_Local_later_future **future, std_status *status);
API_MUST_USE std_poll api_Local_later_poll(api_Local_later_future *future, std_waker waker, uint32_t *out, std_status *status);
void api_Local_later_future_free(api_Local_later_future *future);
uint32_t api_Local_visit(const api_Local *self, uint32_t (*f)(void *data), void *f_data, std_status *status);
uint32_t api_Local_visit_ref(api_Local_ref self, uint32_t (*f)(void *data), void *f_data, std_status *status);
uint32_t api_Local_visit_ref_homed(api_Local_ref self, uint32_t (*f)(void *data), void *f_data, std_status *status);
typedef struct api_Local_poll_count_future api_Local_poll_count_future;
API_MUST_USE api_Local_poll_count_future *api_Local_poll_count(const api_Local *self, std_status *status);
API_MUST_USE std_poll api_Local_poll_count_start(const api_Local *self, uint32_t *out, api_Local_poll_count_future **future, std_status *status);
API_MUST_USE std_poll api_Local_poll_count_poll(api_Local_poll_count_future *future, std_waker waker, uint32_t *out, std_status *status);
void api_Local_poll_count_future_free(api_Local_poll_count_future *future);
uint64_t api_Local_thread_number(const api_Local *self, std_status *status);
uint64_t api_Local_thread_number_ref(api_Local_ref self, std_status *status);
uint64_t api_Local_thread_number_ref_homed(api_Local_ref self, std_status *status);
bool api_Local_on_own_thread(const api_Local *self, std_status *status);
bool api_Local_on_own_thread_ref(api_Local_ref self, std_status *status);
bool api_Local_on_own_thread_ref_homed(api_Local_ref self, std_status *status);
void api_Badge_free(api_Badge *self);
void api_Badge_drop(api_Badge *self, std_status *status);
API_MUST_USE api_Badge *api_Badge_clone(const api_Badge *self, std_status *status);
bool api_Badge_eq(const api_Badge *a, const api_Badge *b, std_status *status);
API_MUST_USE api_Badge *api_Badge_default(void);
API_MUST_USE api_Badge *api_Badge_default_homed(void);
bool api_Badge_on_own_thread(const api_Badge *self, std_status *status);
void api_Fudged_free(api_Fudged *self);
void api_Fudged_drop(api_Fudged *self, std_status *status);
static inline api_Fudged_ref api_Fudged_as_ref(const api_Fudged *self) {
	api_Fudged_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Fudged_mut api_Fudged_as_mut(api_Fudged *self) {
	api_Fudged_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Fudged *api_Fudged_clone(const api_Fudged *self, std_status *status);
API_MUST_USE std_buf api_Fudged_debug(const api_Fudged *self, std_status *status);
API_MUST_USE api_Fudged *api_Fudged_clone_ref(api_Fudged_ref self, std_status *status);
API_MUST_USE std_buf api_Fudged_debug_ref(api_Fudged_ref self, std_status *status);
API_MUST_USE api_Fudged *api_Fudged_new(uint64_t n);
uint64_t api_Fudged_n(const api_Fudged *self, std_status *status);
uint64_t api_Fudged_n_ref(api_Fudged_ref self, std_status *status);
void api_Plain_free(api_Plain *self);
void api_Plain_drop(api_Plain *self, std_status *status);
static inline api_Plain_ref api_Plain_as_ref(const api_Plain *self) {
	api_Plain_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Plain_mut api_Plain_as_mut(api_Plain *self) {
	api_Plain_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
bool api_Plain_eq(const api_Plain *a, const api_Plain *b, std_status *status);
uint64_t api_Plain_hash(const api_Plain *self, std_status *status);
API_MUST_USE std_buf api_Plain_debug(const api_Plain *self, std_status *status);
bool api_Plain_eq_ref(api_Plain_ref a, api_Plain_ref b, std_status *status);
uint64_t api_Plain_hash_ref(api_Plain_ref self, std_status *status);
API_MUST_USE std_buf api_Plain_debug_ref(api_Plain_ref self, std_status *status);
uint64_t api_Plain_n_get(const api_Plain *self, std_status *status);
uint64_t api_Plain_n_get_ref(api_Plain_ref self, std_status *status);
void api_Plain_n_set(api_Plain *self, uint64_t value, std_status *status);
void api_Plain_n_set_ref(api_Plain_mut self, uint64_t value, std_status *status);
bool api_Plain_on_get(const api_Plain *self, std_status *status);
bool api_Plain_on_get_ref(api_Plain_ref self, std_status *status);
void api_Plain_on_set(api_Plain *self, bool value, std_status *status);
void api_Plain_on_set_ref(api_Plain_mut self, bool value, std_status *status);
API_MUST_USE api_Plain *api_Plain_new(uint64_t n, bool on);
uint64_t api_Plain_count(const api_Plain *self, std_status *status);
uint64_t api_Plain_count_ref(api_Plain_ref self, std_status *status);
void api_Plain_recount(api_Plain *self, uint64_t n, std_status *status);
void api_Plain_recount_ref(api_Plain_mut self, uint64_t n, std_status *status);
uint64_t api_Plain_steps(const api_Plain *self, std_status *status);
uint64_t api_Plain_steps_ref(api_Plain_ref self, std_status *status);
uint32_t api_Plain_locals(const api_Plain *self, std_status *status);
uint32_t api_Plain_locals_ref(api_Plain_ref self, std_status *status);
uint32_t api_Plain_visit(const api_Plain *self, std_status *status);
uint32_t api_Plain_visit_ref(api_Plain_ref self, std_status *status);
API_MUST_USE api_Plain *api_Plain_again(const api_Plain *self, std_status *status);
API_MUST_USE api_Plain *api_Plain_again_ref(api_Plain_ref self, std_status *status);
API_MUST_USE api_Plain *api_Plain_again_if_on(const api_Plain *self, std_status *status);
API_MUST_USE api_Plain *api_Plain_again_if_on_ref(api_Plain_ref self, std_status *status);
api_PlainFields api_Plain_fields(const api_Plain *self, std_status *status);
api_PlainFields api_Plain_fields_ref(api_Plain_ref self, std_status *status);
API_MUST_USE api_PlainState *api_Plain_state(const api_Plain *self, std_status *status);
API_MUST_USE api_PlainState *api_Plain_state_ref(api_Plain_ref self, std_status *status);
API_MUST_USE api_vec_u64 api_Plain_beside(const api_Plain *self, std_buf text, std_status *status);
API_MUST_USE api_vec_u64 api_Plain_beside_ref(api_Plain_ref self, api_str_arg text, std_status *status);
void api_PlainState_free(api_PlainState *self);
static inline api_PlainState_ref api_PlainState_as_ref(const api_PlainState *self) {
	api_PlainState_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_PlainState_mut api_PlainState_as_mut(api_PlainState *self) {
	api_PlainState_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
bool api_PlainState_eq(const api_PlainState *a, const api_PlainState *b, std_status *status);
API_MUST_USE std_buf api_PlainState_debug(const api_PlainState *self, std_status *status);
bool api_PlainState_eq_ref(api_PlainState_ref a, api_PlainState_ref b, std_status *status);
API_MUST_USE std_buf api_PlainState_debug_ref(api_PlainState_ref self, std_status *status);
void api_Labeled_free(api_Labeled *self);
void api_Labeled_drop(api_Labeled *self, std_status *status);
static inline api_Labeled_ref api_Labeled_as_ref(const api_Labeled *self) {
	api_Labeled_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Labeled_mut api_Labeled_as_mut(api_Labeled *self) {
	api_Labeled_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
bool api_Labeled_eq(const api_Labeled *a, const api_Labeled *b, std_status *status);
uint64_t api_Labeled_hash(const api_Labeled *self, std_status *status);
API_MUST_USE std_buf api_Labeled_debug(const api_Labeled *self, std_status *status);
bool api_Labeled_eq_ref(api_Labeled_ref a, api_Labeled_ref b, std_status *status);
uint64_t api_Labeled_hash_ref(api_Labeled_ref self, std_status *status);
API_MUST_USE std_buf api_Labeled_debug_ref(api_Labeled_ref self, std_status *status);
API_MUST_USE api_Labeled *api_Labeled_new(std_buf label);
API_MUST_USE std_buf api_Labeled_label(const api_Labeled *self, std_status *status);
std_str_ref api_Labeled_label_ref(api_Labeled_ref self, std_status *status);
void api_Gauge_free(api_Gauge *self);
void api_Gauge_drop(api_Gauge *self, std_status *status);
bool api_Gauge_borrowed(const api_Gauge *self);
static inline api_Gauge_ref api_Gauge_as_ref(const api_Gauge *self) {
	api_Gauge_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Gauge_mut api_Gauge_as_mut(api_Gauge *self) {
	api_Gauge_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Gauge *api_Gauge_clone(const api_Gauge *self, std_status *status);
API_MUST_USE api_Gauge *api_Gauge_clone_ref(api_Gauge_ref self, std_status *status);
API_MUST_USE api_Gauge *api_Gauge_new(uint64_t level);
void api_Gauge_set(const api_Gauge *self, uint64_t level, std_status *status);
void api_Gauge_set_ref(api_Gauge_ref self, uint64_t level, std_status *status);
uint64_t api_Gauge_level(const api_Gauge *self, std_status *status);
uint64_t api_Gauge_level_ref(api_Gauge_ref self, std_status *status);
uint64_t api_Gauge_into_level(api_Gauge *self, std_status *status);
typedef struct api_Gauge_later_future api_Gauge_later_future;
API_MUST_USE api_Gauge_later_future *api_Gauge_later(const api_Gauge *self, std_status *status);
API_MUST_USE std_poll api_Gauge_later_start(const api_Gauge *self, uint64_t *out, api_Gauge_later_future **future, std_status *status);
API_MUST_USE std_poll api_Gauge_later_poll(api_Gauge_later_future *future, std_waker waker, uint64_t *out);
void api_Gauge_later_future_free(api_Gauge_later_future *future);
API_MUST_USE api_Gauge_later_future *api_Gauge_later_ref(api_Gauge_ref self, std_status *status);
API_MUST_USE std_poll api_Gauge_later_start_ref(api_Gauge_ref self, uint64_t *out, api_Gauge_later_future **future, std_status *status);
typedef struct api_Gauge_reaches_future api_Gauge_reaches_future;
API_MUST_USE api_Gauge_reaches_future *api_Gauge_reaches(const api_Gauge *self, uint64_t this_, std_status *status);
API_MUST_USE std_poll api_Gauge_reaches_start(const api_Gauge *self, uint64_t this_, bool *out, api_Gauge_reaches_future **future, std_status *status);
API_MUST_USE std_poll api_Gauge_reaches_poll(api_Gauge_reaches_future *future, std_waker waker, bool *out);
void api_Gauge_reaches_future_free(api_Gauge_reaches_future *future);
API_MUST_USE api_Gauge_reaches_future *api_Gauge_reaches_ref(api_Gauge_ref self, uint64_t this_, std_status *status);
API_MUST_USE std_poll api_Gauge_reaches_start_ref(api_Gauge_ref self, uint64_t this_, bool *out, api_Gauge_reaches_future **future, std_status *status);
void api_Latch_free(api_Latch *self);
static inline api_Latch_ref api_Latch_as_ref(const api_Latch *self) {
	api_Latch_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Latch_mut api_Latch_as_mut(api_Latch *self) {
	api_Latch_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Latch *api_Latch_clone(const api_Latch *self, std_status *status);
API_MUST_USE api_Latch *api_Latch_clone_ref(api_Latch_ref self, std_status *status);
API_MUST_USE api_Latch *api_Latch_default(void);
bool api_Latch_set(const api_Latch *self, uint32_t value, std_status *status);
bool api_Latch_set_ref(api_Latch_ref self, uint32_t value, std_status *status);
api_option_u32 api_Latch_get(const api_Latch *self, std_status *status);
api_option_u32 api_Latch_get_ref(api_Latch_ref self, std_status *status);
void api_Token_free(api_Token *self);
void api_Token_drop(api_Token *self, std_status *status);
static inline api_Token_ref api_Token_as_ref(const api_Token *self) {
	api_Token_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Token_mut api_Token_as_mut(api_Token *self) {
	api_Token_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Token *api_Token_clone(const api_Token *self, std_status *status);
API_MUST_USE api_Token *api_Token_clone_ref(api_Token_ref self, std_status *status);
uint32_t api_Token_id_get(const api_Token *self, std_status *status);
uint32_t api_Token_id_get_ref(api_Token_ref self, std_status *status);
void api_Token_id_set(api_Token *self, uint32_t value, std_status *status);
void api_Token_id_set_ref(api_Token_mut self, uint32_t value, std_status *status);
API_MUST_USE api_Token *api_Token_new(uint32_t id);
API_MUST_USE api_vec_Token api_Token_twice(const api_Token *self, std_status *status);
API_MUST_USE api_vec_Token api_Token_twice_ref(api_Token_ref self, std_status *status);
void api_Stack_free(api_Stack *self);
void api_Stack_drop(api_Stack *self, std_status *status);
static inline api_Stack_ref api_Stack_as_ref(const api_Stack *self) {
	api_Stack_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Stack_mut api_Stack_as_mut(api_Stack *self) {
	api_Stack_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE std_buf api_Stack_debug(const api_Stack *self, std_status *status);
API_MUST_USE std_buf api_Stack_debug_ref(api_Stack_ref self, std_status *status);
API_MUST_USE api_Stack *api_Stack_default(void);
API_MUST_USE api_Stack *api_Stack_new(void);
void api_Stack_push(api_Stack *self, api_Counter *item, std_status *status);
void api_Stack_push_ref(api_Stack_mut self, api_Counter *item, std_status *status);
API_MUST_USE api_Counter *api_Stack_pop(api_Stack *self, std_status *status);
API_MUST_USE api_Counter *api_Stack_pop_ref(api_Stack_mut self, std_status *status);
size_t api_Stack_depth(const api_Stack *self, std_status *status);
size_t api_Stack_depth_ref(api_Stack_ref self, std_status *status);
uint64_t api_Stack_depth_past_Point(const api_Stack *self, api_Point from, std_status *status);
uint64_t api_Stack_depth_past_Point_ref(api_Stack_ref self, api_Point from, std_status *status);
uint64_t api_Stack_depth_past_Counter(const api_Stack *self, const api_Counter *from, std_status *status);
uint64_t api_Stack_depth_past_Counter_ref(api_Stack_ref self, api_Counter_ref from, std_status *status);
uint64_t api_Stack_depth_past_Size(const api_Stack *self, api_Size from, std_status *status);
uint64_t api_Stack_depth_past_Size_ref(api_Stack_ref self, api_Size from, std_status *status);
uint64_t api_Stack_depth_past_Wrap_u32(const api_Stack *self, api_Wrap_u32 from, std_status *status);
uint64_t api_Stack_depth_past_Wrap_u32_ref(api_Stack_ref self, api_Wrap_u32 from, std_status *status);
uint64_t api_Stack_depth_past_polar_Point(const api_Stack *self, api_polar_Point from, std_status *status);
uint64_t api_Stack_depth_past_polar_Point_ref(api_Stack_ref self, api_polar_Point from, std_status *status);
void api_Refusal_free(api_Refusal *self);
void api_Refusal_drop(api_Refusal *self, std_status *status);
static inline api_Refusal_ref api_Refusal_as_ref(const api_Refusal *self) {
	api_Refusal_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Refusal_mut api_Refusal_as_mut(api_Refusal *self) {
	api_Refusal_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE std_buf api_Refusal_to_string(const api_Refusal *self, std_status *status);
API_MUST_USE std_buf api_Refusal_debug(const api_Refusal *self, std_status *status);
API_MUST_USE std_buf api_Refusal_to_string_ref(api_Refusal_ref self, std_status *status);
API_MUST_USE std_buf api_Refusal_debug_ref(api_Refusal_ref self, std_status *status);
void api_Fault_free(api_Fault *self);
static inline api_Fault_ref api_Fault_as_ref(const api_Fault *self) {
	api_Fault_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Fault_mut api_Fault_as_mut(api_Fault *self) {
	api_Fault_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE std_buf api_Fault_to_string(const api_Fault *self, std_status *status);
API_MUST_USE std_buf api_Fault_debug(const api_Fault *self, std_status *status);
API_MUST_USE std_buf api_Fault_to_string_ref(api_Fault_ref self, std_status *status);
API_MUST_USE std_buf api_Fault_debug_ref(api_Fault_ref self, std_status *status);
void api_c_free(api_c *self);
static inline api_c_ref api_c_as_ref(const api_c *self) {
	api_c_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_c_mut api_c_as_mut(api_c *self) {
	api_c_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
bool api_c_eq(const api_c *a, const api_c *b, std_status *status);
API_MUST_USE std_buf api_c_debug(const api_c *self, std_status *status);
bool api_c_eq_ref(api_c_ref a, api_c_ref b, std_status *status);
API_MUST_USE std_buf api_c_debug_ref(api_c_ref self, std_status *status);
API_MUST_USE api_c *api_c_new(uint8_t value);
void api_Quantity_free(api_Quantity *self);
static inline api_Quantity_ref api_Quantity_as_ref(const api_Quantity *self) {
	api_Quantity_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Quantity_mut api_Quantity_as_mut(api_Quantity *self) {
	api_Quantity_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
bool api_Quantity_eq(const api_Quantity *a, const api_Quantity *b, std_status *status);
int8_t api_Quantity_partial_cmp(const api_Quantity *a, const api_Quantity *b, std_status *status);
API_MUST_USE std_buf api_Quantity_debug(const api_Quantity *self, std_status *status);
bool api_Quantity_eq_ref(api_Quantity_ref a, api_Quantity_ref b, std_status *status);
int8_t api_Quantity_partial_cmp_ref(api_Quantity_ref a, api_Quantity_ref b, std_status *status);
API_MUST_USE std_buf api_Quantity_debug_ref(api_Quantity_ref self, std_status *status);
API_MUST_USE api_Quantity *api_Quantity_new(int64_t value, uint32_t unit);
void api_Pass_free(api_Pass *self);
void api_Pass_drop(api_Pass *self, std_status *status);
static inline api_Pass_ref api_Pass_as_ref(const api_Pass *self) {
	api_Pass_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Pass_mut api_Pass_as_mut(api_Pass *self) {
	api_Pass_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
bool api_Pass_eq(const api_Pass *a, const api_Pass *b, std_status *status);
int8_t api_Pass_partial_cmp(const api_Pass *a, const api_Pass *b, std_status *status);
int8_t api_Pass_cmp(const api_Pass *a, const api_Pass *b, std_status *status);
API_MUST_USE std_buf api_Pass_debug(const api_Pass *self, std_status *status);
bool api_Pass_eq_ref(api_Pass_ref a, api_Pass_ref b, std_status *status);
int8_t api_Pass_partial_cmp_ref(api_Pass_ref a, api_Pass_ref b, std_status *status);
int8_t api_Pass_cmp_ref(api_Pass_ref a, api_Pass_ref b, std_status *status);
API_MUST_USE std_buf api_Pass_debug_ref(api_Pass_ref self, std_status *status);
API_MUST_USE api_Pass *api_Pass_new(uint32_t number);
uint32_t api_Pass_redeem(api_Pass *self, std_status *status);
void api_Key_free(api_Key *self);
void api_Key_drop(api_Key *self, std_status *status);
bool api_Key_borrowed(const api_Key *self);
static inline api_Key_ref api_Key_as_ref(const api_Key *self) {
	api_Key_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Key_mut api_Key_as_mut(api_Key *self) {
	api_Key_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Key *api_Key_clone(const api_Key *self, std_status *status);
bool api_Key_eq(const api_Key *a, const api_Key *b, std_status *status);
uint64_t api_Key_hash(const api_Key *self, std_status *status);
API_MUST_USE std_buf api_Key_debug(const api_Key *self, std_status *status);
API_MUST_USE api_Key *api_Key_clone_ref(api_Key_ref self, std_status *status);
bool api_Key_eq_ref(api_Key_ref a, api_Key_ref b, std_status *status);
uint64_t api_Key_hash_ref(api_Key_ref self, std_status *status);
API_MUST_USE std_buf api_Key_debug_ref(api_Key_ref self, std_status *status);
API_MUST_USE api_Key *api_Key_new(std_buf name);
API_MUST_USE api_Key *api_Key_new_ref(api_str_arg name, std_status *status);
uint64_t api_Key_hash_of(const api_Key *self, std_status *status);
uint64_t api_Key_hash_of_ref(api_Key_ref self, std_status *status);
void api_Pinboard_free(api_Pinboard *self);
void api_Pinboard_drop(api_Pinboard *self, std_status *status);
static inline api_Pinboard_ref api_Pinboard_as_ref(const api_Pinboard *self) {
	api_Pinboard_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Pinboard_mut api_Pinboard_as_mut(api_Pinboard *self) {
	api_Pinboard_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE std_buf api_Pinboard_debug(const api_Pinboard *self, std_status *status);
API_MUST_USE std_buf api_Pinboard_debug_ref(api_Pinboard_ref self, std_status *status);
API_MUST_USE api_Pinboard *api_Pinboard_default(void);
API_MUST_USE api_Pinboard *api_Pinboard_new(void);
void api_Pinboard_post(const api_Pinboard *self, std_buf text, std_status *status);
void api_Pinboard_post_ref(api_Pinboard_ref self, api_str_arg text, std_status *status);
API_MUST_USE std_buf api_Pinboard_posts(const api_Pinboard *self, std_status *status);
API_MUST_USE std_buf api_Pinboard_posts_ref(api_Pinboard_ref self, std_status *status);
API_MUST_USE std_buf api_Pinboard_take_posts(const api_Pinboard *self, std_status *status);
API_MUST_USE std_buf api_Pinboard_take_posts_ref(api_Pinboard_ref self, std_status *status);
void api_Pinboard_clear(api_Pinboard *self, std_status *status);
void api_Pinboard_clear_ref(api_Pinboard_mut self, std_status *status);
void api_Book_free(api_Book *self);
void api_Book_drop(api_Book *self, std_status *status);
static inline api_Book_ref api_Book_as_ref(const api_Book *self) {
	api_Book_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Book_mut api_Book_as_mut(api_Book *self) {
	api_Book_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Book *api_Book_clone(const api_Book *self, std_status *status);
bool api_Book_eq(const api_Book *a, const api_Book *b, std_status *status);
API_MUST_USE std_buf api_Book_debug(const api_Book *self, std_status *status);
API_MUST_USE api_Book *api_Book_clone_ref(api_Book_ref self, std_status *status);
bool api_Book_eq_ref(api_Book_ref a, api_Book_ref b, std_status *status);
API_MUST_USE std_buf api_Book_debug_ref(api_Book_ref self, std_status *status);
API_MUST_USE api_Book *api_Book_new(std_buf title, uint32_t pages);
API_MUST_USE api_Book *api_Book_new_ref(api_str_arg title, uint32_t pages, std_status *status);
API_MUST_USE std_buf api_Book_title(const api_Book *self, std_status *status);
std_str_ref api_Book_title_ref(api_Book_ref self, std_status *status);
uint32_t api_Book_pages(const api_Book *self, std_status *status);
uint32_t api_Book_pages_ref(api_Book_ref self, std_status *status);
void api_Book_retitle(api_Book *self, std_buf title, std_status *status);
void api_Book_retitle_ref(api_Book_mut self, api_str_arg title, std_status *status);
bool api_Book_same(const api_Book *self, const api_Book *other, std_status *status);
bool api_Book_same_ref(api_Book_ref self, api_Book_ref other, std_status *status);
void api_UniqueKey_free(api_UniqueKey *self);
void api_UniqueKey_drop(api_UniqueKey *self, std_status *status);
static inline api_UniqueKey_ref api_UniqueKey_as_ref(const api_UniqueKey *self) {
	api_UniqueKey_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_UniqueKey_mut api_UniqueKey_as_mut(api_UniqueKey *self) {
	api_UniqueKey_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
bool api_UniqueKey_eq(const api_UniqueKey *a, const api_UniqueKey *b, std_status *status);
uint64_t api_UniqueKey_hash(const api_UniqueKey *self, std_status *status);
int8_t api_UniqueKey_partial_cmp(const api_UniqueKey *a, const api_UniqueKey *b, std_status *status);
int8_t api_UniqueKey_cmp(const api_UniqueKey *a, const api_UniqueKey *b, std_status *status);
bool api_UniqueKey_eq_ref(api_UniqueKey_ref a, api_UniqueKey_ref b, std_status *status);
uint64_t api_UniqueKey_hash_ref(api_UniqueKey_ref self, std_status *status);
int8_t api_UniqueKey_partial_cmp_ref(api_UniqueKey_ref a, api_UniqueKey_ref b, std_status *status);
int8_t api_UniqueKey_cmp_ref(api_UniqueKey_ref a, api_UniqueKey_ref b, std_status *status);
API_MUST_USE api_UniqueKey *api_UniqueKey_new(std_buf name);
API_MUST_USE std_buf api_UniqueKey_name(const api_UniqueKey *self, std_status *status);
API_MUST_USE std_buf api_UniqueKey_name_ref(api_UniqueKey_ref self, std_status *status);
void api_CopyKey_free(api_CopyKey *self);
void api_CopyKey_drop(api_CopyKey *self, std_status *status);
bool api_CopyKey_borrowed(const api_CopyKey *self);
API_MUST_USE api_CopyKey *api_CopyKey_clone(const api_CopyKey *self, std_status *status);
bool api_CopyKey_eq(const api_CopyKey *a, const api_CopyKey *b, std_status *status);
uint64_t api_CopyKey_hash(const api_CopyKey *self, std_status *status);
API_MUST_USE api_CopyKey *api_CopyKey_new(uint32_t id);
void api_KeyBag_free(api_KeyBag *self);
void api_KeyBag_drop(api_KeyBag *self, std_status *status);
static inline api_KeyBag_ref api_KeyBag_as_ref(const api_KeyBag *self) {
	api_KeyBag_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_KeyBag_mut api_KeyBag_as_mut(api_KeyBag *self) {
	api_KeyBag_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
bool api_KeyBag_eq(const api_KeyBag *a, const api_KeyBag *b, std_status *status);
uint64_t api_KeyBag_hash(const api_KeyBag *self, std_status *status);
bool api_KeyBag_eq_ref(api_KeyBag_ref a, api_KeyBag_ref b, std_status *status);
uint64_t api_KeyBag_hash_ref(api_KeyBag_ref self, std_status *status);
API_MUST_USE api_Key *api_KeyBag_key_get(const api_KeyBag *self, std_status *status);
api_Key_ref api_KeyBag_key_get_ref(api_KeyBag_ref self, std_status *status);
void api_KeyBag_key_set(api_KeyBag *self, api_Key *value, std_status *status);
void api_KeyBag_key_set_ref(api_KeyBag_mut self, api_Key *value, std_status *status);
API_MUST_USE api_KeyBag *api_KeyBag_new(api_Key *key, std_status *status);
void api_clash_Seed_free(api_clash_Seed *self);
static inline api_clash_Seed_ref api_clash_Seed_as_ref(const api_clash_Seed *self) {
	api_clash_Seed_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_clash_Seed_mut api_clash_Seed_as_mut(api_clash_Seed *self) {
	api_clash_Seed_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_clash_Seed *api_clash_Seed_default(void);
API_MUST_USE api_clash_Seed *api_clash_Seed_default_(void);
uint32_t api_clash_Seed_value(const api_clash_Seed *self, std_status *status);
uint32_t api_clash_Seed_value_ref(api_clash_Seed_ref self, std_status *status);
bool api_clash_Seed_bool(const api_clash_Seed *self, std_status *status);
bool api_clash_Seed_bool_ref(api_clash_Seed_ref self, std_status *status);
void api_clash_Empty_string_free(api_clash_Empty_string *self);
static inline api_clash_Empty_string_ref api_clash_Empty_string_as_ref(const api_clash_Empty_string *self) {
	api_clash_Empty_string_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_clash_Empty_string_mut api_clash_Empty_string_as_mut(api_clash_Empty_string *self) {
	api_clash_Empty_string_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
bool api_clash_Empty_string_is_empty(const api_clash_Empty_string *self, std_status *status);
bool api_clash_Empty_string_is_empty_ref(api_clash_Empty_string_ref self, std_status *status);
void api_clash_Store_free(api_clash_Store *self);
static inline api_clash_Store_ref api_clash_Store_as_ref(const api_clash_Store *self) {
	api_clash_Store_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_clash_Store_mut api_clash_Store_as_mut(api_clash_Store *self) {
	api_clash_Store_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_clash_Store *api_clash_Store_new(uint32_t count);
uint32_t api_clash_Store_free_(const api_clash_Store *self, std_status *status);
uint32_t api_clash_Store_free_ref(api_clash_Store_ref self, std_status *status);
uint32_t api_clash_Store_close(const api_clash_Store *self, std_status *status);
uint32_t api_clash_Store_close_ref(api_clash_Store_ref self, std_status *status);
void api_clash_Store_wait(const api_clash_Store *self, std_status *status);
void api_clash_Store_wait_ref(api_clash_Store_ref self, std_status *status);
void api_clash_Store_finalize(const api_clash_Store *self, std_status *status);
void api_clash_Store_finalize_ref(api_clash_Store_ref self, std_status *status);
uint32_t api_clash_Store_take(const api_clash_Store *self, api_Ticket ticket, std_status *status);
uint32_t api_clash_Store_take_ref(api_clash_Store_ref self, api_Ticket ticket, std_status *status);
uint32_t api_clash_Store_take_(api_Ticket ticket);
uint32_t api_clash_Store_count_(void);
uint32_t api_clash_Store_count(const api_clash_Store *self, std_status *status);
uint32_t api_clash_Store_count_ref(api_clash_Store_ref self, std_status *status);
API_MUST_USE api_clash_Store *api_clash_Store_open_(void);
uint32_t api_clash_Store_open(const api_clash_Store *self, std_status *status);
uint32_t api_clash_Store_open_ref(api_clash_Store_ref self, std_status *status);
void api_clash_Reader_free(api_clash_Reader *self);
void api_clash_Reader_drop(api_clash_Reader *self, std_status *status);
static inline api_clash_Reader_ref api_clash_Reader_as_ref(const api_clash_Reader *self) {
	api_clash_Reader_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_clash_Reader_mut api_clash_Reader_as_mut(api_clash_Reader *self) {
	api_clash_Reader_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_clash_Reader *api_clash_Reader_new(std_buf bytes);
API_MUST_USE bool api_clash_Reader_read_byte(api_clash_Reader *self, uint8_t *out, api_clash_Malformed *err, std_status *status);
API_MUST_USE bool api_clash_Reader_read_byte_ref(api_clash_Reader_mut self, uint8_t *out, api_clash_Malformed *err, std_status *status);
API_MUST_USE bool api_clash_Reader_unread_byte(api_clash_Reader *self, api_clash_Malformed *err, std_status *status);
API_MUST_USE bool api_clash_Reader_unread_byte_ref(api_clash_Reader_mut self, api_clash_Malformed *err, std_status *status);
void api_clash_Reader_wait(const api_clash_Reader *self, uint64_t ms, std_status *status);
void api_clash_Reader_wait_ref(api_clash_Reader_ref self, uint64_t ms, std_status *status);
void api_clash_Notch_free(api_clash_Notch_ *self);
bool api_clash_Notch_borrowed(const api_clash_Notch_ *self);
static inline api_clash_Notch_ref api_clash_Notch_as_ref(const api_clash_Notch_ *self) {
	api_clash_Notch_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_clash_Notch_mut api_clash_Notch_as_mut(api_clash_Notch_ *self) {
	api_clash_Notch_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_clash_Notch_ *api_clash_Notch_clone(const api_clash_Notch_ *self, std_status *status);
bool api_clash_Notch_eq(const api_clash_Notch_ *a, const api_clash_Notch_ *b, std_status *status);
uint64_t api_clash_Notch_hash(const api_clash_Notch_ *self, std_status *status);
int8_t api_clash_Notch_partial_cmp(const api_clash_Notch_ *a, const api_clash_Notch_ *b, std_status *status);
int8_t api_clash_Notch_cmp(const api_clash_Notch_ *a, const api_clash_Notch_ *b, std_status *status);
API_MUST_USE std_buf api_clash_Notch_to_string(const api_clash_Notch_ *self, std_status *status);
API_MUST_USE std_buf api_clash_Notch_debug(const api_clash_Notch_ *self, std_status *status);
API_MUST_USE api_clash_Notch_ *api_clash_Notch_clone_ref(api_clash_Notch_ref self, std_status *status);
bool api_clash_Notch_eq_ref(api_clash_Notch_ref a, api_clash_Notch_ref b, std_status *status);
uint64_t api_clash_Notch_hash_ref(api_clash_Notch_ref self, std_status *status);
int8_t api_clash_Notch_partial_cmp_ref(api_clash_Notch_ref a, api_clash_Notch_ref b, std_status *status);
int8_t api_clash_Notch_cmp_ref(api_clash_Notch_ref a, api_clash_Notch_ref b, std_status *status);
API_MUST_USE std_buf api_clash_Notch_to_string_ref(api_clash_Notch_ref self, std_status *status);
API_MUST_USE std_buf api_clash_Notch_debug_ref(api_clash_Notch_ref self, std_status *status);
API_MUST_USE api_clash_Notch_ *api_clash_Notch_default(void);
API_MUST_USE api_clash_Notch_ *api_clash_Notch_new(uint32_t count);
uint32_t api_clash_Notch_count(const api_clash_Notch_ *self, std_status *status);
uint32_t api_clash_Notch_count_ref(api_clash_Notch_ref self, std_status *status);
void api_Spawned_free(api_Spawned *self);
void api_Spawned_drop(api_Spawned *self, std_status *status);
static inline api_Spawned_ref api_Spawned_as_ref(const api_Spawned *self) {
	api_Spawned_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Spawned_mut api_Spawned_as_mut(api_Spawned *self) {
	api_Spawned_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Spawned *api_Spawned_new(uint32_t (*task)(void *data), void *task_data, void (*task_free)(void *data));
uint32_t api_Spawned_join(api_Spawned *self, std_status *status);
void api_LogThread_free(api_LogThread *self);
void api_LogThread_drop(api_LogThread *self, std_status *status);
static inline api_LogThread_ref api_LogThread_as_ref(const api_LogThread *self) {
	api_LogThread_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_LogThread_mut api_LogThread_as_mut(api_LogThread *self) {
	api_LogThread_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_LogThread *api_LogThread_new(api_Log log, std_buf line);
bool api_LogThread_join(api_LogThread *self, std_status *status);
void api_LogKeeper_free(api_LogKeeper *self);
static inline api_LogKeeper_ref api_LogKeeper_as_ref(const api_LogKeeper *self) {
	api_LogKeeper_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_LogKeeper_mut api_LogKeeper_as_mut(api_LogKeeper *self) {
	api_LogKeeper_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_LogKeeper *api_LogKeeper_new(api_Log log);
void api_Pinned_free(api_Pinned *self);
void api_Pinned_drop(api_Pinned *self, std_status *status);
static inline api_Pinned_ref api_Pinned_as_ref(const api_Pinned *self) {
	api_Pinned_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Pinned_mut api_Pinned_as_mut(api_Pinned *self) {
	api_Pinned_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
uint64_t api_Pinned_value_get(const api_Pinned *self, std_status *status);
uint64_t api_Pinned_value_get_ref(api_Pinned_ref self, std_status *status);
uint64_t api_Pinned_value_get_ref_homed(api_Pinned_ref self, std_status *status);
void api_Pinned_value_set(api_Pinned *self, uint64_t value, std_status *status);
void api_Pinned_value_set_ref(api_Pinned_mut self, uint64_t value, std_status *status);
void api_Pinned_value_set_ref_homed(api_Pinned_mut self, uint64_t value, std_status *status);
API_MUST_USE api_Pinned *api_Pinned_new(uint64_t value);
API_MUST_USE api_Pinned *api_Pinned_new_homed(uint64_t value);
API_MUST_USE api_Tally *api_Pinned_tally(const api_Pinned *self, std_status *status);
api_Tally_ref api_Pinned_tally_ref(api_Pinned_ref self, std_status *status);
api_Tally_ref api_Pinned_tally_ref_homed(api_Pinned_ref self, std_status *status);
API_MUST_USE api_Part *api_Pinned_part(const api_Pinned *self, std_status *status);
api_Part_ref api_Pinned_part_ref(api_Pinned_ref self, std_status *status);
api_Part_ref api_Pinned_part_ref_homed(api_Pinned_ref self, std_status *status);
void api_Guarded_free(api_Guarded *self);
static inline api_Guarded_ref api_Guarded_as_ref(const api_Guarded *self) {
	api_Guarded_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Guarded_mut api_Guarded_as_mut(api_Guarded *self) {
	api_Guarded_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Guarded *api_Guarded_new(uint64_t n);
uint64_t api_Guarded_n_get(const api_Guarded *self, std_status *status);
uint64_t api_Guarded_n_get_ref(api_Guarded_ref self, std_status *status);
bool api_Guarded_on_get(const api_Guarded *self, std_status *status);
bool api_Guarded_on_get_ref(api_Guarded_ref self, std_status *status);
uint64_t api_Guarded_count(const api_Guarded *self, std_status *status);
uint64_t api_Guarded_count_ref(api_Guarded_ref self, std_status *status);
uint64_t api_Guarded_steps(const api_Guarded *self, std_status *status);
uint64_t api_Guarded_steps_ref(api_Guarded_ref self, std_status *status);
uint32_t api_Guarded_locals(const api_Guarded *self, std_status *status);
uint32_t api_Guarded_locals_ref(api_Guarded_ref self, std_status *status);
uint32_t api_Guarded_visit(const api_Guarded *self, std_status *status);
uint32_t api_Guarded_visit_ref(api_Guarded_ref self, std_status *status);
API_MUST_USE api_Plain *api_Guarded_again(const api_Guarded *self, std_status *status);
API_MUST_USE api_Plain *api_Guarded_again_ref(api_Guarded_ref self, std_status *status);
API_MUST_USE api_Plain *api_Guarded_again_if_on(const api_Guarded *self, std_status *status);
API_MUST_USE api_Plain *api_Guarded_again_if_on_ref(api_Guarded_ref self, std_status *status);
api_PlainFields api_Guarded_fields(const api_Guarded *self, std_status *status);
api_PlainFields api_Guarded_fields_ref(api_Guarded_ref self, std_status *status);
API_MUST_USE api_PlainState *api_Guarded_state(const api_Guarded *self, std_status *status);
API_MUST_USE api_PlainState *api_Guarded_state_ref(api_Guarded_ref self, std_status *status);
API_MUST_USE api_vec_u64 api_Guarded_beside(const api_Guarded *self, std_buf text, std_status *status);
API_MUST_USE api_vec_u64 api_Guarded_beside_ref(api_Guarded_ref self, api_str_arg text, std_status *status);
void api_Barrier_free(api_Barrier *self);
static inline api_Barrier_ref api_Barrier_as_ref(const api_Barrier *self) {
	api_Barrier_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Barrier_mut api_Barrier_as_mut(api_Barrier *self) {
	api_Barrier_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Barrier *api_Barrier_default(void);
API_MUST_USE api_Barrier *api_Barrier_new(void);
void api_Barrier_open(const api_Barrier *self, std_status *status);
void api_Barrier_open_ref(api_Barrier_ref self, std_status *status);
void api_Hooked_free(api_Hooked *self);
void api_Hooked_drop(api_Hooked *self, std_status *status);
static inline api_Hooked_ref api_Hooked_as_ref(const api_Hooked *self) {
	api_Hooked_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Hooked_mut api_Hooked_as_mut(api_Hooked *self) {
	api_Hooked_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
bool api_Hooked_eq(const api_Hooked *a, const api_Hooked *b, std_status *status);
API_MUST_USE std_buf api_Hooked_debug(const api_Hooked *self, std_status *status);
bool api_Hooked_eq_ref(api_Hooked_ref a, api_Hooked_ref b, std_status *status);
API_MUST_USE std_buf api_Hooked_debug_ref(api_Hooked_ref self, std_status *status);
uint64_t api_Hooked_n_get(const api_Hooked *self, std_status *status);
uint64_t api_Hooked_n_get_ref(api_Hooked_ref self, std_status *status);
void api_Hooked_n_set(api_Hooked *self, uint64_t value, std_status *status);
void api_Hooked_n_set_ref(api_Hooked_mut self, uint64_t value, std_status *status);
API_MUST_USE api_Hooked *api_Hooked_new(uint64_t n);
uint64_t api_Hooked_count(const api_Hooked *self, std_status *status);
uint64_t api_Hooked_count_ref(api_Hooked_ref self, std_status *status);
void api_Forged_free(api_Forged *self);
void api_Forged_drop(api_Forged *self, std_status *status);
static inline api_Forged_ref api_Forged_as_ref(const api_Forged *self) {
	api_Forged_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Forged_mut api_Forged_as_mut(api_Forged *self) {
	api_Forged_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
bool api_Forged_eq(const api_Forged *a, const api_Forged *b, std_status *status);
API_MUST_USE std_buf api_Forged_debug(const api_Forged *self, std_status *status);
bool api_Forged_eq_ref(api_Forged_ref a, api_Forged_ref b, std_status *status);
API_MUST_USE std_buf api_Forged_debug_ref(api_Forged_ref self, std_status *status);
uint64_t api_Forged_n_get(const api_Forged *self, std_status *status);
uint64_t api_Forged_n_get_ref(api_Forged_ref self, std_status *status);
void api_Forged_n_set(api_Forged *self, uint64_t value, std_status *status);
void api_Forged_n_set_ref(api_Forged_mut self, uint64_t value, std_status *status);
API_MUST_USE api_Forged *api_Forged_new(uint64_t n);
void api_Part_free(api_Part *self);
void api_Part_drop(api_Part *self, std_status *status);
static inline api_Part_ref api_Part_as_ref(const api_Part *self) {
	api_Part_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Part_mut api_Part_as_mut(api_Part *self) {
	api_Part_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
bool api_Part_eq(const api_Part *a, const api_Part *b, std_status *status);
uint64_t api_Part_hash(const api_Part *self, std_status *status);
API_MUST_USE std_buf api_Part_debug(const api_Part *self, std_status *status);
bool api_Part_eq_ref(api_Part_ref a, api_Part_ref b, std_status *status);
uint64_t api_Part_hash_ref(api_Part_ref self, std_status *status);
API_MUST_USE std_buf api_Part_debug_ref(api_Part_ref self, std_status *status);
uint64_t api_Part_value_get(const api_Part *self, std_status *status);
uint64_t api_Part_value_get_ref(api_Part_ref self, std_status *status);
void api_Part_value_set(api_Part *self, uint64_t value, std_status *status);
void api_Part_value_set_ref(api_Part_mut self, uint64_t value, std_status *status);
void api_Tolled_free(api_Tolled *self);
static inline api_Tolled_ref api_Tolled_as_ref(const api_Tolled *self) {
	api_Tolled_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Tolled_mut api_Tolled_as_mut(api_Tolled *self) {
	api_Tolled_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Tolled *api_Tolled_clone(const api_Tolled *self, std_status *status);
API_MUST_USE std_buf api_Tolled_debug(const api_Tolled *self, std_status *status);
API_MUST_USE api_Tolled *api_Tolled_clone_ref(api_Tolled_ref self, std_status *status);
API_MUST_USE std_buf api_Tolled_debug_ref(api_Tolled_ref self, std_status *status);
API_MUST_USE api_Tolled *api_Tolled_new(uint64_t n);
uint64_t api_Tolled_n(const api_Tolled *self, std_status *status);
uint64_t api_Tolled_n_ref(api_Tolled_ref self, std_status *status);
API_MUST_USE api_vec_Tolled api_Tolled_alone(const api_Tolled *self, std_status *status);
API_MUST_USE api_vec_Tolled api_Tolled_alone_ref(api_Tolled_ref self, std_status *status);
uint64_t api_Tolled_rungs(api_vec_Rung rungs);
uint64_t api_Tolled_rungs_ref(api_set_Rung_ref rungs, std_status *status);
bool api_has_text(api_Note note);
uint64_t api_marked(const api_Mark *api_marked, std_status *status);
API_MUST_USE api_option_Reading api_reading(uint32_t n);
API_MUST_USE std_buf api_reading_debug(uint32_t n);
API_MUST_USE api_option_Reading api_reading_echo(api_option_Reading reading);
void api_reading_bump(api_option_Reading reading, api_option_Reading *reading_out);
void api_reading_bump_ref(api_option_Reading_mut reading, std_status *status);
typedef struct api_after_counter_future api_after_counter_future;
API_MUST_USE api_after_counter_future *api_after_counter(const api_Counter *counter, std_foreign_future first, std_status *status);
API_MUST_USE std_poll api_after_counter_start(const api_Counter *counter, std_foreign_future first, uint64_t *out, api_after_counter_future **future, std_status *status);
API_MUST_USE std_poll api_after_counter_poll(api_after_counter_future *future, std_waker waker, uint64_t *out);
void api_after_counter_future_free(api_after_counter_future *future);
API_MUST_USE api_after_counter_future *api_after_counter_ref(api_Counter_ref counter, std_foreign_future first, std_status *status);
API_MUST_USE std_poll api_after_counter_start_ref(api_Counter_ref counter, std_foreign_future first, uint64_t *out, api_after_counter_future **future, std_status *status);
api_Stage api_advance(api_Stage stage);
void api_names_sorted(api_tuple_Counter_vec_tuple_u32_string named, api_Counter **out0, api_vec_tuple_u32_string *out1, std_status *status);
API_MUST_USE api_option_tuple_Counter_vec_tuple_u32_string api_names_listed(api_option_tuple_Counter_vec_tuple_u32_string named, std_status *status);
void api_regroup(api_tuple_Counter_tuple_Counter_u32 outer, uint32_t *out0, api_tuple_u32_Counter *out1, api_Counter **out2, std_status *status);
void api_only(api_Counter *counter, api_Counter **out0, std_status *status);
void api_widths(uint64_t n, uint8_t *out0, int16_t *out1, uint32_t *out2, uint64_t *out3);
API_MUST_USE bool api_divide(uint64_t a, uint64_t b, uint64_t *out0, uint64_t *out1, api_Error *err);
API_MUST_USE bool api_corner(bool unit, api_tuple_u32_u32 *out, api_Error *err);
typedef struct api_corner_later_future api_corner_later_future;
API_MUST_USE api_corner_later_future *api_corner_later(void);
API_MUST_USE std_poll api_corner_later_start(api_tuple_u32_u32 *out, api_corner_later_future **future);
API_MUST_USE std_poll api_corner_later_poll(api_corner_later_future *future, std_waker waker, api_tuple_u32_u32 *out);
void api_corner_later_future_free(api_corner_later_future *future);
api_option_tuple_u8_i16_u32_u64 api_spread(uint64_t n);
api_option_tuple_usize_usize api_find(std_buf haystack, std_buf needle);
api_option_tuple_usize_usize api_find_ref(api_bytes_arg haystack, api_bytes_arg needle, std_status *status);
API_MUST_USE api_vec_tuple_string_Shape_Point api_rows(api_vec_Point points);
API_MUST_USE api_vec_tuple_string_Shape_Point api_rows_ref(api_slice_Point_arg points, std_status *status);
API_MUST_USE bool api_port(std_buf text, uint16_t *out, std_buf *err);
API_MUST_USE bool api_port_ref(api_str_arg text, uint16_t *out, std_buf *err, std_status *status);
uint32_t api_span(uint32_t start, uint32_t end);
void api_halves(api_Span span, api_tuple_u32_u32 *out0, api_tuple_u32_u32 *out1);
void api_halves_ref(api_Span_arg span, api_tuple_u32_u32 *out0, api_tuple_u32_u32 *out1, std_status *status);
api_option_tuple_option_u32 api_doubled(api_option_tuple_option_u32 value);
API_MUST_USE api_option_tuple_string api_title(bool formal);
API_MUST_USE api_option_tuple_string api_named(std_buf name);
API_MUST_USE api_option_tuple_string api_named_ref(api_str_arg name, std_status *status);
API_MUST_USE api_tuple_bytes api_lent_back(api_tuple_bytes value);
api_tuple_vec_u8_ref api_lent_back_ref(api_tuple_vec_u8_ref value, std_status *status);
API_MUST_USE api_tuple_bytes api_boxed_tuple(std_buf bytes);
void api_swapped(api_tuple_string_u32 pair, uint32_t *out0, std_buf *out1);
bool api_lasting(const api_Draft *draft, std_status *status);
uint32_t api_stored(api_Receipt *receipt, std_status *status);
uint32_t api_tallied(api_Receipt *receipt, std_status *status);
uint32_t api_summed_up_Receipt(api_Receipt *totaled, std_status *status);
uint32_t api_erased(api_Receipt *receipt, std_status *status);
API_MUST_USE api_Name *api_longer(api_Name *a, const api_Name *b, std_status *status);
API_MUST_USE api_Name *api_longer_ref(api_Name *a, api_Name_ref b, std_status *status);
API_MUST_USE api_Name *api_unnamed(void);
uint64_t api_total(api_range_u64 range);
uint32_t api_reach(uint32_t start, uint32_t end);
api_option_u128 api_scaled(std_u128 v, uint64_t by);
API_MUST_USE api_Batch_2 *api_pair(void);
uint64_t api_drain_4(api_Batch *batch, std_status *status);
uint64_t api_drain_4_ref(api_Batch_mut batch, std_status *status);
uint64_t api_drain_2(api_Batch_2 *batch, std_status *status);
uint64_t api_drain_2_ref(api_Batch_2_mut batch, std_status *status);
size_t api_capacities_4_4(const api_Batch *a, const api_Batch *b, std_status *status);
size_t api_capacities_4_4_ref(api_Batch_ref a, api_Batch_ref b, std_status *status);
size_t api_capacities_4_2(const api_Batch *a, const api_Batch_2 *b, std_status *status);
size_t api_capacities_4_2_ref(api_Batch_ref a, api_Batch_2_ref b, std_status *status);
size_t api_capacities_2_4(const api_Batch_2 *a, const api_Batch *b, std_status *status);
size_t api_capacities_2_4_ref(api_Batch_2_ref a, api_Batch_ref b, std_status *status);
size_t api_capacities_2_2(const api_Batch_2 *a, const api_Batch_2 *b, std_status *status);
size_t api_capacities_2_2_ref(api_Batch_2_ref a, api_Batch_2_ref b, std_status *status);
typedef struct api_fill_4_future api_fill_4_future;
API_MUST_USE api_fill_4_future *api_fill_4(api_Batch *batch, uint32_t v, std_status *status);
API_MUST_USE std_poll api_fill_4_start(api_Batch *batch, uint32_t v, api_vec_u32 *out, api_fill_4_future **future, std_status *status);
API_MUST_USE std_poll api_fill_4_poll(api_fill_4_future *future, std_waker waker, api_vec_u32 *out);
void api_fill_4_future_free(api_fill_4_future *future);
API_MUST_USE api_fill_4_future *api_fill_4_ref(api_Batch_mut batch, uint32_t v, std_status *status);
API_MUST_USE std_poll api_fill_4_start_ref(api_Batch_mut batch, uint32_t v, api_vec_u32 *out, api_fill_4_future **future, std_status *status);
typedef struct api_fill_2_future api_fill_2_future;
API_MUST_USE api_fill_2_future *api_fill_2(api_Batch_2 *batch, uint32_t v, std_status *status);
API_MUST_USE std_poll api_fill_2_start(api_Batch_2 *batch, uint32_t v, api_vec_u32 *out, api_fill_2_future **future, std_status *status);
API_MUST_USE std_poll api_fill_2_poll(api_fill_2_future *future, std_waker waker, api_vec_u32 *out);
void api_fill_2_future_free(api_fill_2_future *future);
API_MUST_USE api_fill_2_future *api_fill_2_ref(api_Batch_2_mut batch, uint32_t v, std_status *status);
API_MUST_USE std_poll api_fill_2_start_ref(api_Batch_2_mut batch, uint32_t v, api_vec_u32 *out, api_fill_2_future **future, std_status *status);
api_range_u64 api_widen(api_range_u64 range, uint64_t by);
api_range_usize api_indices(size_t len);
api_bound_isize api_beyond(ptrdiff_t n);
size_t api_count(api_bounds_u64 range);
api_bound_u64 api_end(uint64_t limit);
void api_ends(uint64_t limit, api_bound_u64 *out0, api_bound_u64 *out1);
API_MUST_USE bool api_below(uint64_t n, uint64_t limit, uint64_t *out, api_bounds_u64 *err);
typedef struct api_drive_future api_drive_future;
API_MUST_USE api_drive_future *api_drive(api_Moment start, bool (*poll)(void *data, api_Moment, const api_Waiter *, api_option_Moment *, std_buf *), void *poll_data, void (*poll_free)(void *data));
API_MUST_USE std_poll api_drive_start(api_Moment start, bool (*poll)(void *data, api_Moment, const api_Waiter *, api_option_Moment *, std_buf *), void *poll_data, void (*poll_free)(void *data), std_buf *out, api_drive_future **future);
API_MUST_USE std_poll api_drive_poll(api_drive_future *future, std_waker waker, std_buf *out);
void api_drive_future_free(api_drive_future *future);
API_MUST_USE std_buf api_made(uint32_t n, std_buf (*make)(void *data, uint32_t), void *make_data);
API_MUST_USE api_vec_tuple_string_Ticket api_tickets(api_vec_tuple_string_Ticket entries);
api_Ticket api_reissue(api_Ticket ticket, api_Ticket (*swap)(void *data, api_Ticket), void *swap_data);
api_Ticket api_reissue_lent(api_Ticket ticket, api_Ticket (*swap)(void *data, api_Ticket), void *swap_data);
API_MUST_USE api_Seat api_seat(const api_Mark *mark, uint32_t row, std_status *status);
API_MUST_USE api_option_Seat api_front_seat(api_vec_Seat seats, std_status *status);
api_Seat_ref api_front_seat_ref(api_slice_Seat_ref seats, std_status *status);
uint64_t api_admit(api_tuple_Counter_Mark_Seat_Choice entry, std_status *status);
uint64_t api_choose(api_Choice choice, std_status *status);
uint64_t api_heft(api_tuple_Mark_bytes marked, api_Parcel lent, api_tuple_Counter_bytes moved, std_status *status);
uint64_t api_heft_ref(api_tuple_Mark_bytes marked, api_Parcel_ref lent, api_tuple_Counter_bytes moved, std_status *status);
API_MUST_USE bool api_spend(api_Counter *e, api_Counter *it, uint64_t *out, std_buf *err, std_status *status);
bool api_is_kept(api_Status_2 status);
API_MUST_USE bool api_attempt(bool (*check)(void *data, std_buf *), void *check_data, std_buf *err);
API_MUST_USE bool api_tail(std_foreign_reader file, uint64_t len, std_buf *out0, uint64_t *out1, api_IoError **err);
API_MUST_USE bool api_seek_to(std_foreign_reader file, uint64_t at, uint64_t *out, api_IoError **err);
typedef struct api_halved_future api_halved_future;
API_MUST_USE api_halved_future *api_halved(uint32_t n);
API_MUST_USE std_poll api_halved_start(uint32_t n, api_option_u32 *out, api_halved_future **future);
API_MUST_USE std_poll api_halved_poll(api_halved_future *future, std_waker waker, api_option_u32 *out);
void api_halved_future_free(api_halved_future *future);
typedef struct api_yielded_future api_yielded_future;
API_MUST_USE api_yielded_future *api_yielded(uint32_t value);
API_MUST_USE std_poll api_yielded_start(uint32_t value, uint32_t *out, api_yielded_future **future);
API_MUST_USE std_poll api_yielded_poll(api_yielded_future *future, std_waker waker, uint32_t *out);
void api_yielded_future_free(api_yielded_future *future);
typedef struct api_after_future api_after_future;
API_MUST_USE api_after_future *api_after(std_foreign_future first, uint32_t value);
API_MUST_USE std_poll api_after_start(std_foreign_future first, uint32_t value, uint32_t *out, api_after_future **future);
API_MUST_USE std_poll api_after_poll(api_after_future *future, std_waker waker, uint32_t *out);
void api_after_future_free(api_after_future *future);
typedef struct api_awaited_future api_awaited_future;
API_MUST_USE api_awaited_future *api_awaited(api_payload_future future_);
API_MUST_USE std_poll api_awaited_start(api_payload_future future_, api_payload *out, api_awaited_future **future);
API_MUST_USE std_poll api_awaited_poll(api_awaited_future *future, std_waker waker, api_payload *out);
void api_awaited_future_free(api_awaited_future *future);
typedef struct api_awaited_send_future api_awaited_send_future;
API_MUST_USE api_awaited_send_future *api_awaited_send(api_payload_future future_);
API_MUST_USE std_poll api_awaited_send_start(api_payload_future future_, api_payload *out, api_awaited_send_future **future);
API_MUST_USE std_poll api_awaited_send_poll(api_awaited_send_future *future, std_waker waker, api_payload *out);
void api_awaited_send_future_free(api_awaited_send_future *future);
typedef struct api_widened_future api_widened_future;
API_MUST_USE api_widened_future *api_widened(api_u32_future future_);
API_MUST_USE std_poll api_widened_start(api_u32_future future_, uint64_t *out, api_widened_future **future);
API_MUST_USE std_poll api_widened_poll(api_widened_future *future, std_waker waker, uint64_t *out);
void api_widened_future_free(api_widened_future *future);
typedef struct api_quoted_future api_quoted_future;
API_MUST_USE api_quoted_future *api_quoted(api_string_future future_);
API_MUST_USE std_poll api_quoted_start(api_string_future future_, std_buf *out, api_quoted_future **future);
API_MUST_USE std_poll api_quoted_poll(api_quoted_future *future, std_waker waker, std_buf *out);
void api_quoted_future_free(api_quoted_future *future);
typedef struct api_located_future api_located_future;
API_MUST_USE api_located_future *api_located(api_Label_future future_);
API_MUST_USE std_poll api_located_start(api_Label_future future_, std_buf *out, api_located_future **future);
API_MUST_USE std_poll api_located_poll(api_located_future *future, std_waker waker, std_buf *out);
void api_located_future_free(api_located_future *future);
typedef struct api_adopted_future api_adopted_future;
API_MUST_USE api_adopted_future *api_adopted(api_Counter_future future_);
API_MUST_USE std_poll api_adopted_start(api_Counter_future future_, std_buf *out, api_adopted_future **future);
API_MUST_USE std_poll api_adopted_poll(api_adopted_future *future, std_waker waker, std_buf *out);
void api_adopted_future_free(api_adopted_future *future);
typedef struct api_placed_future api_placed_future;
API_MUST_USE api_placed_future *api_placed(api_result_Point_Error_future future_);
API_MUST_USE std_poll api_placed_start(api_result_Point_Error_future future_, std_buf *out, api_placed_future **future);
API_MUST_USE std_poll api_placed_poll(api_placed_future *future, std_waker waker, std_buf *out);
void api_placed_future_free(api_placed_future *future);
typedef struct api_verified_future api_verified_future;
API_MUST_USE api_verified_future *api_verified(api_result_unit_Error_future future_);
API_MUST_USE std_poll api_verified_start(api_result_unit_Error_future future_, uint32_t *out, api_Error *err, api_verified_future **future);
API_MUST_USE std_poll api_verified_poll(api_verified_future *future, std_waker waker, uint32_t *out, api_Error *err);
void api_verified_future_free(api_verified_future *future);
typedef struct api_framed_future api_framed_future;
API_MUST_USE api_framed_future *api_framed(api_vec_u8_future future_);
API_MUST_USE std_poll api_framed_start(api_vec_u8_future future_, std_buf *out, api_framed_future **future);
API_MUST_USE std_poll api_framed_poll(api_framed_future *future, std_waker waker, std_buf *out);
void api_framed_future_free(api_framed_future *future);
typedef struct api_chunked_future api_chunked_future;
API_MUST_USE api_chunked_future *api_chunked(api_bytes_future future_);
API_MUST_USE std_poll api_chunked_start(api_bytes_future future_, std_buf *out, api_chunked_future **future);
API_MUST_USE std_poll api_chunked_poll(api_chunked_future *future, std_waker waker, std_buf *out);
void api_chunked_future_free(api_chunked_future *future);
typedef struct api_spanned_future api_spanned_future;
API_MUST_USE api_spanned_future *api_spanned(api_box_range_u32_future future_);
API_MUST_USE std_poll api_spanned_start(api_box_range_u32_future future_, std_buf *out, api_spanned_future **future);
API_MUST_USE std_poll api_spanned_poll(api_spanned_future *future, std_waker waker, std_buf *out);
void api_spanned_future_free(api_spanned_future *future);
typedef struct api_gauged_future api_gauged_future;
API_MUST_USE api_gauged_future *api_gauged(api_Needle_f32_future future_);
API_MUST_USE std_poll api_gauged_start(api_Needle_f32_future future_, std_buf *out, api_gauged_future **future);
API_MUST_USE std_poll api_gauged_poll(api_gauged_future *future, std_waker waker, std_buf *out);
void api_gauged_future_free(api_gauged_future *future);
typedef struct api_started_future api_started_future;
API_MUST_USE api_started_future *api_started(api_payload_future future_);
API_MUST_USE std_poll api_started_start(api_payload_future future_, api_payload *out, api_started_future **future);
API_MUST_USE std_poll api_started_poll(api_started_future *future, std_waker waker, api_payload *out);
void api_started_future_free(api_started_future *future);
uint32_t api_starts(void);
typedef struct api_labeled_future api_labeled_future;
API_MUST_USE api_labeled_future *api_labeled(std_buf label, api_payload_future future_);
API_MUST_USE std_poll api_labeled_start(std_buf label, api_payload_future future_, api_payload *out, api_labeled_future **future);
API_MUST_USE std_poll api_labeled_poll(api_labeled_future *future, std_waker waker, api_payload *out);
void api_labeled_future_free(api_labeled_future *future);
API_MUST_USE api_labeled_future *api_labeled_ref(std_str_ref label, api_payload_future future_, std_status *status);
API_MUST_USE std_poll api_labeled_start_ref(std_str_ref label, api_payload_future future_, api_payload *out, api_labeled_future **future, std_status *status);
typedef struct api_both_future api_both_future;
API_MUST_USE api_both_future *api_both(api_payload_future first, api_payload_future second);
API_MUST_USE std_poll api_both_start(api_payload_future first, api_payload_future second, api_payload *out, api_both_future **future);
API_MUST_USE std_poll api_both_poll(api_both_future *future, std_waker waker, api_payload *out);
void api_both_future_free(api_both_future *future);
typedef struct api_consume_future api_consume_future;
API_MUST_USE api_consume_future *api_consume(std_foreign_future future_);
API_MUST_USE std_poll api_consume_start(std_foreign_future future_, uint32_t *out, api_consume_future **future);
API_MUST_USE std_poll api_consume_poll(api_consume_future *future, std_waker waker, uint32_t *out);
void api_consume_future_free(api_consume_future *future);
typedef struct api_within_future api_within_future;
API_MUST_USE api_within_future *api_within(uint32_t polls, api_payload_future future_);
API_MUST_USE std_poll api_within_start(uint32_t polls, api_payload_future future_, api_payload *out, api_Error *err, api_within_future **future);
API_MUST_USE std_poll api_within_poll(api_within_future *future, std_waker waker, api_payload *out, api_Error *err);
void api_within_future_free(api_within_future *future);
typedef struct api_within_at_future api_within_at_future;
API_MUST_USE api_within_at_future *api_within_at(api_Stamp now, api_Stamp deadline, api_payload_future future_);
API_MUST_USE std_poll api_within_at_start(api_Stamp now, api_Stamp deadline, api_payload_future future_, api_payload *out, api_Error *err, api_within_at_future **future);
API_MUST_USE std_poll api_within_at_poll(api_within_at_future *future, std_waker waker, api_payload *out, api_Error *err);
void api_within_at_future_free(api_within_at_future *future);
API_MUST_USE bool api_past(api_Stamp at, api_Stamp deadline, api_Stamp *out, api_Stamp *err);
API_MUST_USE bool api_odd(uint32_t n, uint32_t *out, uint32_t *err);
API_MUST_USE bool api_moment_at(uint64_t ticks, uint64_t rate, api_Moment *out, std_buf *err);
API_MUST_USE bool api_stamp_at(uint64_t millis, api_Stamp *out, std_buf *err);
api_Moment api_shifted(api_Moment moment, api_Moment (*shift)(void *data, api_Moment), void *shift_data);
uint32_t api_jvm_sum(api_JvmField field, api_JvmStatic method, api_OptIn opt);
api_Clocked api_clocked_after(api_Clocked clocked, uint64_t ticks);
uint32_t api_emit(api_Log log, std_buf lines);
uint32_t api_sensed(api_Sensor sensor);
typedef struct api_counted_future api_counted_future;
API_MUST_USE api_counted_future *api_counted(uint32_t n, void (*count)(void *data, uint32_t), void *count_data);
API_MUST_USE std_poll api_counted_start(uint32_t n, void (*count)(void *data, uint32_t), void *count_data, uint32_t *out, api_Error *err, api_counted_future **future);
API_MUST_USE std_poll api_counted_poll(api_counted_future *future, std_waker waker, uint32_t *out, api_Error *err);
void api_counted_future_free(api_counted_future *future);
uint32_t api_filter(std_buf lines, bool (*keep)(void *data, uint8_t, std_buf), void *keep_data);
typedef struct api_log_later_future api_log_later_future;
API_MUST_USE api_log_later_future *api_log_later(api_Log log);
API_MUST_USE std_poll api_log_later_start(api_Log log, bool *out, api_log_later_future **future);
API_MUST_USE std_poll api_log_later_poll(api_log_later_future *future, std_waker waker, bool *out);
void api_log_later_future_free(api_log_later_future *future);
uint32_t api_log_counts(api_Log log, uint8_t level, const api_Counter *counter, api_vec_Counter more, std_status *status);
uint32_t api_log_counts_ref(api_Log log, uint8_t level, api_Counter_ref counter, api_vec_Counter more, std_status *status);
bool api_on_first_thread(void);
uint32_t api_locals_dropped(void);
bool api_badges_on_own_thread(api_vec_Badged badges, std_status *status);
api_option_u32 api_badges_held(api_vec_Badged badges, std_status *status);
bool api_badged_fill(api_option_Badged slot, api_option_Badged *slot_out, std_status *status);
bool api_badged_fill_homed(api_option_Badged slot, api_option_Badged *slot_out, std_status *status);
API_MUST_USE api_Local *api_local_by_badges(api_vec_Badged badges, std_status *status);
API_MUST_USE api_Local *api_local_by_badges_homed(api_vec_Badged badges, std_status *status);
API_MUST_USE api_Local *api_local_by_badging(api_Badging badging, std_status *status);
API_MUST_USE api_Local *api_local_by_badging_homed(api_Badging badging, std_status *status);
API_MUST_USE api_Local *api_local_by_maybe(api_MaybeBadged maybe, std_status *status);
API_MUST_USE api_Local *api_local_by_maybe_homed(api_MaybeBadged maybe, std_status *status);
API_MUST_USE api_Local *api_local_by_pair(api_tuple_u32_option_Badge pair, std_status *status);
API_MUST_USE api_Local *api_local_by_pair_homed(api_tuple_u32_option_Badge pair, std_status *status);
API_MUST_USE api_vec_Fudged api_fudged_slice(void);
api_slice_Fudged_ref api_fudged_slice_ref(std_status *status);
API_MUST_USE api_Local *api_local_or_new(const api_Local *local, std_status *status);
API_MUST_USE api_Local *api_local_or_new_homed(const api_Local *local, std_status *status);
typedef struct api_local_or_new_later_future api_local_or_new_later_future;
API_MUST_USE api_local_or_new_later_future *api_local_or_new_later(const api_Local *local, std_status *status);
API_MUST_USE std_poll api_local_or_new_later_start(const api_Local *local, api_Local **out, api_local_or_new_later_future **future, std_status *status);
API_MUST_USE std_poll api_local_or_new_later_poll(api_local_or_new_later_future *future, std_waker waker, api_Local **out, std_status *status);
void api_local_or_new_later_future_free(api_local_or_new_later_future *future);
API_MUST_USE api_local_or_new_later_future *api_local_or_new_later_homed(const api_Local *local, std_status *status);
API_MUST_USE std_poll api_local_or_new_later_start_homed(const api_Local *local, api_Local **out, api_local_or_new_later_future **future, std_status *status);
uint32_t api_bump_either(const api_Local *first, const api_Local *second, std_status *status);
uint32_t api_bump_either_ref(const api_Local *first, api_Local_ref second, std_status *status);
uint32_t api_bump_either_ref_homed(const api_Local *first, api_Local_ref second, std_status *status);
uint32_t api_with_local(uint32_t (*f)(void *data, const api_Local *), void *f_data);
uint32_t api_with_local_homed(uint32_t (*f)(void *data, const api_Local *), void *f_data);
uint32_t api_with_mark(uint32_t mark, uint32_t (*f)(void *data), void *f_data);
uint32_t api_thread_mark(void);
typedef struct api_with_local_later_future api_with_local_later_future;
API_MUST_USE api_with_local_later_future *api_with_local_later(uint32_t (*f)(void *data, const api_Local *), void *f_data, void (*f_free)(void *data));
API_MUST_USE std_poll api_with_local_later_start(uint32_t (*f)(void *data, const api_Local *), void *f_data, void (*f_free)(void *data), uint32_t *out, api_with_local_later_future **future);
API_MUST_USE std_poll api_with_local_later_poll(api_with_local_later_future *future, std_waker waker, uint32_t *out, std_status *status);
void api_with_local_later_future_free(api_with_local_later_future *future);
API_MUST_USE api_with_local_later_future *api_with_local_later_homed(uint32_t (*f)(void *data, const api_Local *), void *f_data, void (*f_free)(void *data));
API_MUST_USE std_poll api_with_local_later_start_homed(uint32_t (*f)(void *data, const api_Local *), void *f_data, void (*f_free)(void *data), uint32_t *out, api_with_local_later_future **future);
typedef struct api_local_after_future api_local_after_future;
API_MUST_USE api_local_after_future *api_local_after(void);
API_MUST_USE std_poll api_local_after_start(api_Local **out, api_local_after_future **future);
API_MUST_USE std_poll api_local_after_poll(api_local_after_future *future, std_waker waker, api_Local **out, std_status *status);
void api_local_after_future_free(api_local_after_future *future);
API_MUST_USE api_local_after_future *api_local_after_homed(void);
API_MUST_USE std_poll api_local_after_start_homed(api_Local **out, api_local_after_future **future);
typedef struct api_local_later_future api_local_later_future;
API_MUST_USE api_local_later_future *api_local_later(uint32_t n);
API_MUST_USE std_poll api_local_later_start(uint32_t n, uint32_t *out, api_local_later_future **future);
API_MUST_USE std_poll api_local_later_poll(api_local_later_future *future, std_waker waker, uint32_t *out, std_status *status);
void api_local_later_future_free(api_local_later_future *future);
API_MUST_USE api_local_later_future *api_local_later_homed(uint32_t n);
API_MUST_USE std_poll api_local_later_start_homed(uint32_t n, uint32_t *out, api_local_later_future **future);
typedef struct api_found_later_future api_found_later_future;
API_MUST_USE api_found_later_future *api_found_later(uint32_t n);
API_MUST_USE std_poll api_found_later_start(uint32_t n, uint32_t *out, api_IoError **err, api_found_later_future **future);
API_MUST_USE std_poll api_found_later_poll(api_found_later_future *future, std_waker waker, uint32_t *out, api_IoError **err);
void api_found_later_future_free(api_found_later_future *future);
typedef struct api_poll_tripled_future api_poll_tripled_future;
API_MUST_USE api_poll_tripled_future *api_poll_tripled(uint32_t n);
API_MUST_USE std_poll api_poll_tripled_start(uint32_t n, uint32_t *out, api_poll_tripled_future **future);
API_MUST_USE std_poll api_poll_tripled_poll(api_poll_tripled_future *future, std_waker waker, uint32_t *out, std_status *status);
void api_poll_tripled_future_free(api_poll_tripled_future *future);
API_MUST_USE api_poll_tripled_future *api_poll_tripled_homed(uint32_t n);
API_MUST_USE std_poll api_poll_tripled_start_homed(uint32_t n, uint32_t *out, api_poll_tripled_future **future);
uint64_t api_watch(const api_Gauge *gauge, uint64_t (*watch)(void *data, const api_Gauge *), void *watch_data, std_status *status);
uint64_t api_watch_ref(api_Gauge_ref gauge, uint64_t (*watch)(void *data, const api_Gauge *), void *watch_data, std_status *status);
API_MUST_USE std_buf api_token_bytes(uint32_t id, uint32_t len);
API_MUST_USE std_buf api_token_slice(uint32_t id, uint32_t len, uint32_t of);
API_MUST_USE api_ByteFields api_byte_fields(bool full);
size_t api_check_fields(api_ByteFields value, api_ByteFields borrowed, api_vec_ByteFields batch, api_vec_ByteFields slice);
size_t api_check_fields_ref(api_ByteFields value, api_ByteFields_arg borrowed, api_vec_ByteFields batch, api_slice_ByteFields_arg slice, std_status *status);
size_t api_read_field(size_t (*read)(void *data, std_buf, api_option_option_bytes), void *read_data);
size_t api_call_packet(void (*make)(void *data, api_Packet_slot *), void *make_data);
uint64_t api_call_parcel(void (*make)(void *data, api_Parcel_slot *), void *make_data);
size_t api_call_batch(void (*make)(void *data, uint32_t, api_result_option_PacketBatch_string_slot *), void *make_data, void (*make_free)(void *data));
typedef struct api_return_packet_future api_return_packet_future;
API_MUST_USE api_return_packet_future *api_return_packet(api_Packet_future make);
API_MUST_USE std_poll api_return_packet_start(api_Packet_future make, size_t *out, api_return_packet_future **future);
API_MUST_USE std_poll api_return_packet_poll(api_return_packet_future *future, std_waker waker, size_t *out);
void api_return_packet_future_free(api_return_packet_future *future);
API_MUST_USE api_Packet api_next_packet(api_Packet packet);
API_MUST_USE bool api_fingerprint(std_buf hex, api_array_u8_4 *out, std_buf *err);
API_MUST_USE bool api_fingerprint_ref(api_str_arg hex, api_array_u8_4 *out, std_buf *err, std_status *status);
uint32_t api_dropped(void);
uint32_t api_bump_both(const api_Tally *a, const api_Tally *b, std_status *status);
uint32_t api_bump_both_ref(api_Tally_ref a, api_Tally_ref b, std_status *status);
uint32_t api_offset(uint32_t (*by)(void *data), void *by_data_, uint32_t by_data);
uint32_t api_shift(uint32_t (*by_)(void *data), void *by_data, uint32_t c_by_);
uint64_t api_walk(uint64_t steps, uint64_t (*visit)(void *data, const api_Cursor *), void *visit_data);
uint32_t api_each(uint32_t steps, void (*visit)(void *data, uint32_t), void *visit_data);
uint32_t api_peek(const api_Tally *tally, uint32_t (*peek)(void *data, const api_Tally *), void *peek_data, std_status *status);
uint32_t api_peek_ref(api_Tally_ref tally, uint32_t (*peek)(void *data, const api_Tally *), void *peek_data, std_status *status);
size_t api_len(std_buf payload);
size_t api_len_ref(api_bytes_arg payload, std_status *status);
API_MUST_USE std_buf api_hex(std_buf payload);
API_MUST_USE std_buf api_timed_hex(std_buf payload);
API_MUST_USE std_buf api_sample_hex(std_buf sample);
API_MUST_USE std_buf api_sample_hex_ref(api_bytes_arg sample, std_status *status);
API_MUST_USE std_buf api_queued_hex(std_buf queued);
API_MUST_USE std_buf api_tick_name(api_Label tick);
API_MUST_USE std_buf api_rooted_name(api_Label rooted);
API_MUST_USE std_buf api_stored_text(std_buf stored);
API_MUST_USE std_buf api_stored_text_ref(api_str_arg stored, std_status *status);
API_MUST_USE std_buf api_layer_name(api_Label layer);
API_MUST_USE std_buf api_greet(std_buf name, api_Shape shape);
API_MUST_USE std_buf api_describe(api_Event event);
API_MUST_USE std_buf api_describe_ref(api_Event_ref event, std_status *status);
api_Pair_Size_u8 api_tag(api_Size size, uint8_t tag);
uint8_t api_cross(api_Left_Right_u8 left, api_Right_Left_u8 right);
uint64_t api_kept_Point(api_Point from);
uint64_t api_kept_Counter(api_Counter *from, std_status *status);
uint64_t api_kept_Size(api_Size from);
uint64_t api_kept_Wrap_u32(api_Wrap_u32 from);
uint64_t api_kept_polar_Point(api_polar_Point from);
int32_t api_keep_Point(api_Point kept);
int32_t api_kept_or_Point(api_option_Point kept);
int32_t api_keeper_Point(api_Point keeper);
api_Boxed_u16 api_BOXED(void);
api_Boxed_u8 api_keeps(api_Log log);
uint32_t api_weigh_Point(api_Point from);
uint32_t api_apply_non_zero_u16(api_Pair_non_zero_u16 pair, uint32_t (*f)(void *data, uint16_t), void *f_data);
uint32_t api_apply_u32(api_Pair_u32 pair, uint32_t (*f)(void *data, uint32_t), void *f_data);
uint32_t api_report_non_zero_u16(api_Pair_non_zero_u16 pair, api_Log log);
uint32_t api_report_u32(api_Pair_u32 pair, api_Log log);
uint32_t api_tally_LogCount(api_Log log);
uint32_t api_wind(api_PolarTurn whole, api_polar_Turn part);
uint64_t api_area(api_Size size);
uint64_t api_seeds_Point_Point(api_Point from);
uint64_t api_seeds_Point_Counter(const api_Counter *from, std_status *status);
uint64_t api_seeds_Point_Counter_ref(api_Counter_ref from, std_status *status);
uint64_t api_seeds_Point_Size(api_Size from);
uint64_t api_seeds_Point_Wrap_u32(api_Wrap_u32 from);
uint64_t api_seeds_Point_polar_Point(api_polar_Point from);
uint64_t api_seeds_Counter_Point(api_Point from);
uint64_t api_seeds_Counter_Counter(const api_Counter *from, std_status *status);
uint64_t api_seeds_Counter_Counter_ref(api_Counter_ref from, std_status *status);
uint64_t api_seeds_Counter_Size(api_Size from);
uint64_t api_seeds_Counter_Wrap_u32(api_Wrap_u32 from);
uint64_t api_seeds_Counter_polar_Point(api_polar_Point from);
API_MUST_USE api_Area *api_grow(const api_Area *area, uint32_t by, std_status *status);
API_MUST_USE api_Area *api_grow_ref(api_Area_ref area, uint32_t by, std_status *status);
API_MUST_USE api_Slot_u32 *api_wide(uint32_t value);
API_MUST_USE std_buf api_host(const api_Url *url, std_status *status);
API_MUST_USE std_buf api_host_ref(api_Url_ref url, std_status *status);
API_MUST_USE bool api_resolve(api_Url *base, std_buf path, api_Url **out, std_buf *err, std_status *status);
API_MUST_USE bool api_resolve_ref(api_Url *base, api_str_arg path, api_Url **out, std_buf *err, std_status *status);
API_MUST_USE api_vec_u16 api_ports(api_vec_socket_addr addrs);
std_duration api_doubled_ttl(std_duration ttl);
API_MUST_USE std_buf api_file(std_buf dir, std_buf name);
API_MUST_USE std_buf api_file_ref(std_buf dir, api_str_arg name, std_status *status);
API_MUST_USE std_buf api_stray(void);
void api_visit_stray(void (*visit)(void *data, std_buf), void *visit_data);
api_option_char api_next_char(uint32_t c);
api_option_duration api_extended(std_duration duration, std_duration by);
API_MUST_USE api_vec_option_path api_parents(api_vec_path paths);
API_MUST_USE api_vec_string api_words(std_buf text);
API_MUST_USE api_vec_string api_words_ref(api_str_arg text, std_status *status);
API_MUST_USE std_buf api_sentence(api_vec_string words);
void api_put_number(uint32_t value, std_buf buf, std_buf *buf_out);
std_duration api_second_later(std_duration w235);
API_MUST_USE bool api_digit(std_buf r, std_buf *r_out, uint8_t *out, api_Error *err);
uint32_t api_push_counted(api_tuple_bytes_u32 entry, uint8_t byte, api_tuple_bytes_u32 *entry_out);
uint32_t api_push_counted_ref(api_tuple_vec_u8_u32_mut entry, uint8_t byte, std_status *status);
void api_nudge(api_Point point, int32_t by, api_Point *point_out);
void api_nudge_ref(api_Point_mut point, int32_t by, std_status *status);
void api_nudge_by(api_Point point, const api_Refusal *refusal, api_Point *point_out, std_status *status);
void api_nudge_by_ref(api_Point_mut point, api_Refusal_ref refusal, std_status *status);
API_MUST_USE api_tls_Config *api_secure(std_buf alpn);
API_MUST_USE api_tls_Config *api_secure_ref(api_str_arg alpn, std_status *status);
API_MUST_USE std_buf api_alpn(api_tls_Config *config, std_status *status);
API_MUST_USE std_buf api_alpn_lent(const api_tls_Config *config, std_status *status);
API_MUST_USE api_tls_Cert *api_certify(std_buf der);
API_MUST_USE api_tls_Cert *api_certify_ref(api_bytes_arg der, std_status *status);
typedef struct api_byte_len_future api_byte_len_future;
API_MUST_USE api_byte_len_future *api_byte_len(std_buf bytes);
API_MUST_USE std_poll api_byte_len_start(std_buf bytes, size_t *out, api_byte_len_future **future);
API_MUST_USE std_poll api_byte_len_poll(api_byte_len_future *future, std_waker waker, size_t *out);
void api_byte_len_future_free(api_byte_len_future *future);
API_MUST_USE api_byte_len_future *api_byte_len_ref(std_bytes_ref bytes, std_status *status);
API_MUST_USE std_poll api_byte_len_start_ref(std_bytes_ref bytes, size_t *out, api_byte_len_future **future, std_status *status);
size_t api_cert_len(const api_tls_Cert *cert, std_status *status);
API_MUST_USE std_buf api_cert_der(api_tls_Cert *cert, std_status *status);
size_t api_chain_len(api_vec_tls_Cert chain, std_status *status);
API_MUST_USE bool api_verify(const api_tls_Cert *cert, uint32_t *out, std_buf *err, std_status *status);
API_MUST_USE bool api_parse_cert(std_buf text, uint32_t *out, std_buf *err);
API_MUST_USE bool api_parse_cert_ref(std_str_ref text, uint32_t *out, std_buf *err, std_status *status);
typedef struct api_parse_later_future api_parse_later_future;
API_MUST_USE api_parse_later_future *api_parse_later(std_buf text);
API_MUST_USE std_poll api_parse_later_start(std_buf text, uint32_t *out, std_buf *err, api_parse_later_future **future);
API_MUST_USE std_poll api_parse_later_poll(api_parse_later_future *future, std_waker waker, uint32_t *out, std_buf *err);
void api_parse_later_future_free(api_parse_later_future *future);
API_MUST_USE api_parse_later_future *api_parse_later_ref(std_str_ref text, std_status *status);
API_MUST_USE std_poll api_parse_later_start_ref(std_str_ref text, uint32_t *out, std_buf *err, api_parse_later_future **future, std_status *status);
API_MUST_USE api_tls_Resolver *api_resolver(std_buf name);
API_MUST_USE api_tls_Resolver *api_resolver_ref(api_str_arg name, std_status *status);
API_MUST_USE std_buf api_resolved(api_tls_Resolver *resolver, std_status *status);
API_MUST_USE api_IoError *api_failure(std_buf message);
API_MUST_USE api_IoError *api_failure_ref(api_str_arg message, std_status *status);
API_MUST_USE std_buf api_failure_message(const api_IoError *error, std_status *status);
API_MUST_USE std_buf api_failure_message_ref(api_IoError_ref error, std_status *status);
API_MUST_USE std_buf api_failure_kind(api_IoError *error, std_status *status);
api_option_i32 api_failure_code(api_IoError *error, std_status *status);
API_MUST_USE bool api_attempt_io(int32_t code, std_buf message, bool invalid, uint32_t *out, api_IoError **err);
API_MUST_USE bool api_attempt_io_ref(int32_t code, api_str_arg message, bool invalid, uint32_t *out, api_IoError **err, std_status *status);
API_MUST_USE bool api_attempt_futures_io(int32_t code, uint32_t *out, api_IoError **err);
API_MUST_USE api_std_num_ParseIntError *api_unparsed(std_buf text);
API_MUST_USE api_std_num_ParseIntError *api_unparsed_ref(api_str_arg text, std_status *status);
API_MUST_USE std_buf api_unparsed_message(const api_std_num_ParseIntError *error, std_status *status);
API_MUST_USE std_buf api_unparsed_kind(api_std_num_ParseIntError *error, std_status *status);
uint32_t api_sum_all(api_vec_u32 items);
API_MUST_USE api_Counter *api_heavier_Counter(const api_Counter *a, const api_Counter *b, std_status *status);
api_Counter_ref api_heavier_Counter_ref(api_Counter_ref a, api_Counter_ref b, std_status *status);
uint64_t api_weigh_all_Counter(api_vec_Counter items, std_status *status);
size_t api_offered_len(api_vec_bytes alpns);
API_MUST_USE std_buf api_join_words(api_vec_string words);
API_MUST_USE bool api_resume(std_buf alpn, uint32_t seconds, api_tls_Session **out, std_buf *err);
API_MUST_USE bool api_resume_ref(api_str_arg alpn, uint32_t seconds, api_tls_Session **out, std_buf *err, std_status *status);
size_t api_either(std_buf text);
typedef struct api_either_later_future api_either_later_future;
API_MUST_USE api_either_later_future *api_either_later(std_buf text);
API_MUST_USE std_poll api_either_later_start(std_buf text, size_t *out, api_either_later_future **future);
API_MUST_USE std_poll api_either_later_poll(api_either_later_future *future, std_waker waker, size_t *out);
void api_either_later_future_free(api_either_later_future *future);
API_MUST_USE std_buf api_prefixed(std_buf payload, std_buf prefix);
API_MUST_USE std_buf api_prefixed_ref(api_bytes_arg payload, std_buf prefix, std_status *status);
int32_t api_sum_lists(api_vec_i32 a, api_vec_i32 b, api_vec_i32 c);
int32_t api_coordinates(api_option_Point point);
API_MUST_USE api_vec_bytes api_chunks(std_buf bytes, size_t size);
API_MUST_USE api_vec_bytes api_chunks_ref(api_bytes_arg bytes, size_t size, std_status *status);
API_MUST_USE api_vec_Counter api_counters(api_vec_string names);
uint64_t api_worth(api_vec_Counter some, api_vec_Counter boxed, std_status *status);
api_option_u64 api_held_count(api_option_tuple_Counter held, std_status *status);
API_MUST_USE api_Counter *api_boxed_counter(std_buf name);
API_MUST_USE std_buf api_boxed_name(api_Counter *boxed, std_status *status);
uint32_t api_less(uint32_t value, uint32_t _value);
API_MUST_USE api_vec_u32 api_sums(api_vec_vec_u32 rows);
API_MUST_USE api_vec_vec_u32 api_least(api_vec_vec_u32 sets);
void api_split_last(api_vec_i32 items, api_vec_i32 *out0, uint32_t *out1);
uint64_t api_sum_u32(api_vec_u32 items);
uint64_t api_sum_u32_ref(api_slice_u32_arg items, std_status *status);
API_MUST_USE api_vec_i64 api_doubled_i64(api_vec_i64 items);
API_MUST_USE api_vec_i64 api_doubled_i64_ref(api_slice_i64_arg items, std_status *status);
API_MUST_USE api_vec_u64 api_visit_chunks(std_buf payload, size_t size, uint64_t (*visit)(void *data, std_buf), void *visit_data);
API_MUST_USE api_vec_u64 api_visit_chunks_ref(api_bytes_arg payload, size_t size, uint64_t (*visit)(void *data, std_buf), void *visit_data, std_status *status);
uint64_t api_scanned(api_Scan scan, std_buf payload);
API_MUST_USE api_vec_f64 api_boxed_floats(api_vec_f64 items);
api_Point api_summed(api_vec_Point points);
std_duration api_breadth(api_Limits_duration limits);
API_MUST_USE api_Limits_bytes api_byte_limits(std_buf low, std_buf high);
API_MUST_USE std_buf api_joined(api_vec_bytes parts);
API_MUST_USE std_buf api_joined_ref(api_slice_bytes_arg parts, std_status *status);
API_MUST_USE std_buf api_first_of(api_vec_string items);
api_string_ref api_first_of_ref(api_slice_string_ref items, std_status *status);
uint64_t api_read_len(std_buf reader);
uint64_t api_read_len_ref(api_bytes_arg reader, std_status *status);
size_t api_longest(api_vec_string words);
API_MUST_USE std_buf api_encode(const api_Json *value, std_status *status);
API_MUST_USE std_buf api_encode_ref(api_Json_ref value, std_status *status);
API_MUST_USE api_Json *api_tagged(api_Json *doc, std_buf tag, std_status *status);
API_MUST_USE api_Json *api_tagged_ref(api_Json *doc, api_str_arg tag, std_status *status);
API_MUST_USE api_vec_tuple_string_Json api_entries(api_vec_tuple_string_Json entries, std_buf tag, std_status *status);
API_MUST_USE api_vec_tuple_string_Json api_entries_ref(api_vec_tuple_string_Json entries, api_str_arg tag, std_status *status);
API_MUST_USE api_vec_tuple_string_Json api_sections(api_vec_tuple_string_Json entries, std_status *status);
API_MUST_USE api_Instant *api_now(void);
API_MUST_USE api_Instant *api_later(const api_Instant *at, std_duration by, std_status *status);
std_duration api_since(const api_Instant *later, const api_Instant *earlier, std_status *status);
bool api_has_instant(api_Instant *at, std_status *status);
api_option_Level api_louder(api_option_Level filter);
API_MUST_USE std_buf api_spell(api_option_Level filter);
API_MUST_USE api_vec_string api_GREETINGS(void);
API_MUST_USE api_vec_u32 api_PRIMES(void);
API_MUST_USE api_vec_Counter api_numbered(api_vec_string names);
void api_nexts(std_socket_addr_v4 v4, std_socket_addr_v6 v6, std_socket_addr_v4 *out0, std_socket_addr_v6 *out1);
void api_next_ips(std_ipv4_addr v4, std_ipv6_addr v6, std_ipv4_addr *out0, std_ipv6_addr *out1);
std_ip_addr api_flip(std_ip_addr ip);
API_MUST_USE std_buf api_reasons(api_vec_tuple_Counter_Refusal pairs, api_option_tuple_Counter_Refusal last, std_status *status);
size_t api_excuse(std_buf note, api_tuple_bytes_Refusal entry, std_status *status);
uint32_t api_relay(api_Log log, api_vec_Refusal refusals, std_status *status);
API_MUST_USE bool api_refuse(std_buf reason, uint32_t *out, api_Refusal **err);
API_MUST_USE bool api_refuse_ref(api_str_arg reason, uint32_t *out, api_Refusal **err, std_status *status);
API_MUST_USE bool api_jam(uint32_t n, uint32_t *out, api_Fault **err);
api_Platform api_platform(void);
uint32_t api_pointer_bits(api_Platform platform);
api_Labelled api_same_labelled(api_Labelled labelled);
api_Placement api_placement(void);
bool api_is_family(api_Family family);
uint32_t api_wasm_only(void);
API_MUST_USE bool api_wasm_take(api_Counter *counter, uint64_t *out, api_Error *err, std_status *status);
void api_wasm_log(api_Log log);
uint64_t api_booth_count(api_Booth booth, std_status *status);
api_Page api_page(void);
uint32_t api_beats(api_Beat beat);
uint8_t api_paired(uint8_t (*f)(void *data), void *f_data, uint8_t (*f_unwind)(void *data), void *f_unwind_data);
int32_t api_same(double a, double b);
int32_t api_errno(void);
bool api_assert(bool holds);
uint8_t api_offsetof(uint8_t field);
API_MUST_USE bool api_return_values(api_Point point, bool fail, api_Point *point_out, std_buf *out0, api_option_tuple_u8_i16_u32_u64 *out1, api_vec_bytes *out2, api_Error *err);
API_MUST_USE bool api_return_values_ref(api_Point_mut point, bool fail, std_buf *out0, api_option_tuple_u8_i16_u32_u64 *out1, api_vec_bytes *out2, api_Error *err, std_status *status);
API_MUST_USE bool api_return_moved(api_Counter *counter, bool fail, api_Counter **out, api_Error *err, std_status *status);
api_NonZeros api_non_zeros(void);
API_MUST_USE std_buf api_describe_non_zeros(api_NonZeros non_zeros);
api_option_non_zero_u64 api_next_hop(api_option_non_zero_u64 hop);
uint16_t api_farther_hop(api_Pair_non_zero_u16 hops);
int32_t api_WEXITSTATUS(int32_t status);
std_duration api_same_duration(std_duration v);
uint64_t api_same_u64(uint64_t v);
size_t api_same_usize(size_t v);
ptrdiff_t api_same_isize(ptrdiff_t v);
std_u128 api_same_u128(std_u128 v);
uint32_t api_same_char(uint32_t v);
API_MUST_USE std_buf api_same_string(std_buf v);
API_MUST_USE std_buf api_same_path(std_buf v);
std_socket_addr api_same_socket_addr(std_socket_addr v);
std_socket_addr_v4 api_same_socket_addr_v4(std_socket_addr_v4 v);
std_socket_addr_v6 api_same_socket_addr_v6(std_socket_addr_v6 v);
std_ip_addr api_same_ip_addr(std_ip_addr v);
API_MUST_USE std_buf api_unescaped(std_buf text);
API_MUST_USE std_buf api_unescaped_ref(std_str_ref text, std_status *status);
typedef struct api_unescaped_later_future api_unescaped_later_future;
API_MUST_USE api_unescaped_later_future *api_unescaped_later(std_buf text);
API_MUST_USE std_poll api_unescaped_later_start(std_buf text, std_buf *out, api_unescaped_later_future **future);
API_MUST_USE std_poll api_unescaped_later_poll(api_unescaped_later_future *future, std_waker waker, std_buf *out);
void api_unescaped_later_future_free(api_unescaped_later_future *future);
API_MUST_USE api_unescaped_later_future *api_unescaped_later_ref(std_str_ref text, std_status *status);
API_MUST_USE std_poll api_unescaped_later_start_ref(std_str_ref text, std_buf *out, api_unescaped_later_future **future, std_status *status);
typedef struct api_unescaped_maybe_future api_unescaped_maybe_future;
API_MUST_USE api_unescaped_maybe_future *api_unescaped_maybe(std_buf text);
API_MUST_USE std_poll api_unescaped_maybe_start(std_buf text, std_buf *out, api_unescaped_maybe_future **future);
API_MUST_USE std_poll api_unescaped_maybe_poll(api_unescaped_maybe_future *future, std_waker waker, std_buf *out);
void api_unescaped_maybe_future_free(api_unescaped_maybe_future *future);
API_MUST_USE std_buf api_unzeroed(std_buf bytes);
API_MUST_USE std_buf api_unzeroed_ref(std_bytes_ref bytes, std_status *status);
uint8_t api_deprecated(uint8_t note);
uint8_t api_deprecated_(uint8_t note);
uint8_t api_all_2(uint8_t note);
uint8_t api_all_(uint8_t note);
api_Knob api_knob(api_Dial dial);
typedef struct api_level_later_future api_level_later_future;
API_MUST_USE api_level_later_future *api_level_later(api_Dial dial);
API_MUST_USE std_poll api_level_later_start(api_Dial dial, uint64_t *out, api_level_later_future **future);
API_MUST_USE std_poll api_level_later_poll(api_level_later_future *future, std_waker waker, uint64_t *out);
void api_level_later_future_free(api_level_later_future *future);
API_MUST_USE bool api_turned(api_Dial dial, api_Turner turner, api_Dial *out, api_Error *err);
uint32_t api_undone(api_Undo undo, uint32_t n);
uint32_t api_unwound(void);
size_t api_measured(size_t (*f)(void *data), void *f_data);
ptrdiff_t api_negated(ptrdiff_t (*f)(void *data), void *f_data);
uint32_t api_lettered(uint32_t (*f)(void *data), void *f_data);
typedef struct api_lettered_soon_future api_lettered_soon_future;
API_MUST_USE api_lettered_soon_future *api_lettered_soon(const api_Local *local, uint32_t (*f)(void *data), void *f_data, void (*f_free)(void *data), std_status *status);
API_MUST_USE std_poll api_lettered_soon_start(const api_Local *local, uint32_t (*f)(void *data), void *f_data, void (*f_free)(void *data), uint32_t *out, api_lettered_soon_future **future, std_status *status);
API_MUST_USE std_poll api_lettered_soon_poll(api_lettered_soon_future *future, std_waker waker, uint32_t *out, std_status *status);
void api_lettered_soon_future_free(api_lettered_soon_future *future);
API_MUST_USE api_lettered_soon_future *api_lettered_soon_homed(const api_Local *local, uint32_t (*f)(void *data), void *f_data, void (*f_free)(void *data), std_status *status);
API_MUST_USE std_poll api_lettered_soon_start_homed(const api_Local *local, uint32_t (*f)(void *data), void *f_data, void (*f_free)(void *data), uint32_t *out, api_lettered_soon_future **future, std_status *status);
typedef struct api_lettered_later_future api_lettered_later_future;
API_MUST_USE api_lettered_later_future *api_lettered_later(const api_Local *local, uint32_t (*f)(void *data), void *f_data, void (*f_free)(void *data), std_status *status);
API_MUST_USE std_poll api_lettered_later_start(const api_Local *local, uint32_t (*f)(void *data), void *f_data, void (*f_free)(void *data), uint32_t *out, api_lettered_later_future **future, std_status *status);
API_MUST_USE std_poll api_lettered_later_poll(api_lettered_later_future *future, std_waker waker, uint32_t *out, std_status *status);
void api_lettered_later_future_free(api_lettered_later_future *future);
API_MUST_USE api_lettered_later_future *api_lettered_later_homed(const api_Local *local, uint32_t (*f)(void *data), void *f_data, void (*f_free)(void *data), std_status *status);
API_MUST_USE std_poll api_lettered_later_start_homed(const api_Local *local, uint32_t (*f)(void *data), void *f_data, void (*f_free)(void *data), uint32_t *out, api_lettered_later_future **future, std_status *status);
typedef struct api_lettered_with_local_future api_lettered_with_local_future;
API_MUST_USE api_lettered_with_local_future *api_lettered_with_local(uint32_t (*f)(void *data, const api_Local *), void *f_data, void (*f_free)(void *data));
API_MUST_USE std_poll api_lettered_with_local_start(uint32_t (*f)(void *data, const api_Local *), void *f_data, void (*f_free)(void *data), uint32_t *out, api_lettered_with_local_future **future);
API_MUST_USE std_poll api_lettered_with_local_poll(api_lettered_with_local_future *future, std_waker waker, uint32_t *out, std_status *status);
void api_lettered_with_local_future_free(api_lettered_with_local_future *future);
API_MUST_USE api_lettered_with_local_future *api_lettered_with_local_homed(uint32_t (*f)(void *data, const api_Local *), void *f_data, void (*f_free)(void *data));
API_MUST_USE std_poll api_lettered_with_local_start_homed(uint32_t (*f)(void *data, const api_Local *), void *f_data, void (*f_free)(void *data), uint32_t *out, api_lettered_with_local_future **future);
uint32_t api_bumped(uint32_t n, uint32_t (*f)(void *data), void *f_data, uint32_t *n_out);
uint32_t api_bumped_ref(api_u32_mut n, uint32_t (*f)(void *data), void *f_data, std_status *status);
size_t api_stretched(api_Stretch stretch);
API_MUST_USE bool api_halve(uint32_t v, uint32_t *out);
API_MUST_USE api_Pinboard *api_shared_pinboard(void);
bool api_is_shared_pinboard(api_Pinboard *pinboard, std_buf text, std_status *status);
bool api_is_shared_pinboard_ref(api_Pinboard *pinboard, api_str_arg text, std_status *status);
API_MUST_USE api_Gauge *api_shared_gauge(void);
bool api_is_shared_gauge(api_Gauge *gauge, uint64_t level, std_status *status);
API_MUST_USE api_vec_result_u32_string api_doubled_results(api_vec_result_u32_string results);
API_MUST_USE api_vec_result_u32_string api_results(uint32_t n);
API_MUST_USE std_buf api_described(api_vec_result_u32_string results);
API_MUST_USE std_buf api_given(api_option_option_u32 v);
API_MUST_USE api_option_option_string api_spelled(uint32_t n);
uint32_t api_sum_three(api_vec_u16 v);
uint64_t api_sum_pairs(api_vec_vec_u32 v);
uint64_t api_sum_triples(api_vec_vec_u32 v);
std_u128 api_negated_wide(std_u128 v);
API_MUST_USE api_vec_tuple_string_u32 api_word_counts(std_buf text);
API_MUST_USE api_vec_tuple_string_u32 api_word_counts_ref(api_str_arg text, std_status *status);
uint32_t api_count_of(api_vec_tuple_string_u32 counts, std_buf word);
uint32_t api_count_of_ref(api_vec_tuple_string_u32 counts, api_str_arg word, std_status *status);
API_MUST_USE api_Grid api_grid(uint32_t n);
bool api_same_grid(api_Grid a, api_Grid b);
API_MUST_USE api_vec_tuple_u32_u32 api_doubled_counts(api_vec_tuple_u32_u32 counts);
API_MUST_USE std_buf api_fallen(void);
API_MUST_USE std_buf api_interned_name(std_static_str name);
API_MUST_USE std_buf api_first_word(std_buf text);
std_str_ref api_first_word_ref(std_str_ref text, std_status *status);
API_MUST_USE std_buf api_head(std_buf bytes, uint32_t n);
std_bytes_ref api_head_ref(std_bytes_ref bytes, uint32_t n, std_status *status);
API_MUST_USE bool api_catalog(const api_Book *first, const api_Book *second, bool fail, api_Book **out0, api_Book **out1, uint32_t *out2, api_Book **err, std_status *status);
API_MUST_USE bool api_catalog_ref(api_Book_ref first, api_Book_ref second, bool fail, api_Book_ref *out0, api_Book_ref *out1, uint32_t *out2, api_Book_ref *err, std_status *status);
void api_pair_mut(api_Shelf *shelf, api_Book **out0, api_Book **out1, std_status *status);
void api_pair_mut_ref(api_Shelf_mut shelf, api_Book_mut *out0, api_Book_mut *out1, std_status *status);
typedef struct api_read_later_future api_read_later_future;
API_MUST_USE api_read_later_future *api_read_later(api_Book *book, const api_Book *other, const api_Leaf *first, const api_Leaf *second, std_status *status);
API_MUST_USE std_poll api_read_later_start(api_Book *book, const api_Book *other, const api_Leaf *first, const api_Leaf *second, uint32_t *out, api_read_later_future **future, std_status *status);
API_MUST_USE std_poll api_read_later_poll(api_read_later_future *future, std_waker waker, uint32_t *out);
void api_read_later_future_free(api_read_later_future *future);
API_MUST_USE api_read_later_future *api_read_later_ref(api_Book_mut book, api_Book_ref other, api_Leaf_ref first, api_Leaf_ref second, std_status *status);
API_MUST_USE std_poll api_read_later_start_ref(api_Book_mut book, api_Book_ref other, api_Leaf_ref first, api_Leaf_ref second, uint32_t *out, api_read_later_future **future, std_status *status);
API_MUST_USE api_Book *api_thicker(const api_Book *a, const api_Book *b, std_status *status);
api_Book_ref api_thicker_ref(api_Book_ref a, api_Book_ref b, std_status *status);
API_MUST_USE api_Book *api_classic(void);
api_Book_ref api_classic_ref(std_status *status);
API_MUST_USE api_Book *api_first_over(const api_Shelf *shelf, const api_Book *than, std_status *status);
api_Book_ref api_first_over_ref(api_Shelf_ref shelf, api_Book_ref than, std_status *status);
API_MUST_USE api_vec_Key api_shared_keys(void);
API_MUST_USE api_vec_tuple_Key_u32 api_shared_key_map(void);
bool api_has_entry(api_vec_PathEntry keys, api_PathEntry key);
bool api_has_entry_ref(api_hash_set_PathEntry_ref keys, api_PathEntry key, std_status *status);
uint32_t api_read_word(api_Word word);
uint32_t api_read_word_ref(api_Word_ref word, std_status *status);
api_Word api_word_view(api_Word word);
api_Word_ref api_word_view_ref(api_Word_ref word, std_status *status);
API_MUST_USE std_buf api_label_name(api_Label label);
api_string_ref api_label_name_ref(api_Label_ref label, std_status *status);
API_MUST_USE std_buf api_text_of(std_buf name);
std_str_ref api_text_of_ref(api_string_ref name, std_status *status);
API_MUST_USE api_vec_Point api_suffix(api_vec_Point points);
api_slice_Point_ref api_suffix_ref(api_slice_Point_ref points, std_status *status);
API_MUST_USE api_vec_Point api_points_view(api_vec_Point points);
api_slice_Point_ref api_points_view_ref(api_vec_Point_ref points, std_status *status);
API_MUST_USE api_vec_string api_cow_words(api_Label label);
API_MUST_USE api_vec_string api_cow_words_ref(api_Label_arg label, std_status *status);
api_Ticket api_first_ticket(api_vec_Ticket items, api_Ticket fallback);
api_Ticket api_first_ticket_ref(api_slice_Ticket_ref items, api_Ticket fallback, std_status *status);
void api_rename_label(api_Label label, std_buf name, api_Label *label_out);
void api_rename_label_ref(api_Label_mut label, std_buf name, std_status *status);
API_MUST_USE std_buf api_array_view(api_array_u8_3 input);
std_bytes_ref api_array_view_ref(api_array_u8_3_ref input, std_status *status);
API_MUST_USE std_buf api_vec_view(std_buf input);
std_bytes_ref api_vec_view_ref(api_vec_u8_ref input, std_status *status);
API_MUST_USE std_buf api_bytes_view(std_buf input);
std_bytes_ref api_bytes_view_ref(api_bytes_ref input, std_status *status);
uint64_t api_crowded(api_Reading reading, api_Stamp a, api_Stamp b, uint64_t n0, uint64_t n1, uint64_t n2, uint64_t n3, uint64_t n4, uint64_t n5, uint64_t n6, uint64_t n7, uint64_t n8, uint64_t n9, uint64_t n10, uint64_t n11, uint64_t n12, uint64_t n13, uint64_t n14, uint64_t n15, uint64_t n16, uint64_t n17, uint64_t n18, uint64_t n19, uint64_t n20, uint64_t n21, uint64_t n22, uint64_t n23, uint64_t n24, uint64_t n25, uint64_t n26, uint64_t n27, uint64_t n28, uint64_t n29, uint64_t n30, uint64_t n31, uint64_t n32, uint64_t n33, uint64_t n34, uint64_t n35, uint64_t n36, uint64_t n37, uint64_t n38, uint64_t n39, uint64_t n40, uint64_t n41, uint64_t n42, uint64_t n43, uint64_t n44, uint64_t n45, uint64_t n46, uint64_t n47, uint64_t n48, uint64_t n49, uint64_t n50, uint64_t n51, uint64_t n52, uint64_t n53, uint64_t n54, uint64_t n55, uint64_t n56, uint64_t n57, uint64_t n58, uint64_t n59, uint64_t n60, uint64_t n61, uint64_t n62, uint64_t n63, uint64_t n64, uint64_t n65, uint64_t n66, uint64_t n67, uint64_t n68, uint64_t n69, uint64_t n70, uint64_t n71, uint64_t n72, uint64_t n73, uint64_t n74, uint64_t n75, uint64_t n76, uint64_t n77, uint64_t n78, uint64_t n79, uint64_t n80, uint64_t n81, uint64_t n82, uint64_t n83, uint64_t n84, uint64_t n85, uint64_t n86, uint64_t n87, uint64_t n88, uint64_t n89, uint64_t n90, uint64_t n91, uint64_t n92, uint64_t n93, uint64_t n94, uint64_t n95, uint64_t n96, uint64_t n97, uint64_t n98, uint64_t n99, uint64_t n100, uint64_t n101, uint64_t n102, uint64_t n103, uint64_t n104, uint64_t n105, uint64_t n106, uint64_t n107, uint64_t n108, uint64_t n109, uint64_t n110, uint64_t n111, uint64_t n112, uint64_t n113, uint64_t n114, uint64_t n115, uint64_t n116, uint64_t n117, uint64_t n118);
uint64_t api_crammed(api_Moment a, api_Moment b, uint64_t n0, uint64_t n1, uint64_t n2, uint64_t n3, uint64_t n4, uint64_t n5, uint64_t n6, uint64_t n7, uint64_t n8, uint64_t n9, uint64_t n10, uint64_t n11, uint64_t n12, uint64_t n13, uint64_t n14, uint64_t n15, uint64_t n16, uint64_t n17, uint64_t n18, uint64_t n19, uint64_t n20, uint64_t n21, uint64_t n22, uint64_t n23, uint64_t n24, uint64_t n25, uint64_t n26, uint64_t n27, uint64_t n28, uint64_t n29, uint64_t n30, uint64_t n31, uint64_t n32, uint64_t n33, uint64_t n34, uint64_t n35, uint64_t n36, uint64_t n37, uint64_t n38, uint64_t n39, uint64_t n40, uint64_t n41, uint64_t n42, uint64_t n43, uint64_t n44, uint64_t n45, uint64_t n46, uint64_t n47, uint64_t n48, uint64_t n49, uint64_t n50, uint64_t n51, uint64_t n52, uint64_t n53, uint64_t n54, uint64_t n55, uint64_t n56, uint64_t n57, uint64_t n58, uint64_t n59, uint64_t n60, uint64_t n61, uint64_t n62, uint64_t n63, uint64_t n64, uint64_t n65, uint64_t n66, uint64_t n67, uint64_t n68, uint64_t n69, uint64_t n70, uint64_t n71, uint64_t n72, uint64_t n73, uint64_t n74, uint64_t n75, uint64_t n76, uint64_t n77, uint64_t n78, uint64_t n79, uint64_t n80, uint64_t n81, uint64_t n82, uint64_t n83, uint64_t n84, uint64_t n85, uint64_t n86, uint64_t n87, uint64_t n88, uint64_t n89, uint64_t n90, uint64_t n91, uint64_t n92, uint64_t n93, uint64_t n94, uint64_t n95, uint64_t n96, uint64_t n97, uint64_t n98, uint64_t n99, uint64_t n100, uint64_t n101, uint64_t n102, uint64_t n103, uint64_t n104, uint64_t n105, uint64_t n106, uint64_t n107, uint64_t n108, uint64_t n109, uint64_t n110, uint64_t n111, uint64_t n112, uint64_t n113, uint64_t n114, uint64_t n115, uint64_t n116, uint64_t n117, uint64_t n118, uint64_t n119, uint64_t n120, uint64_t n121, uint64_t n122, uint64_t n123);
API_MUST_USE api_vec_path api_path_keys(api_vec_path keys);
API_MUST_USE api_vec_PathEntry api_path_entries(api_vec_PathEntry keys);
API_MUST_USE api_vec_vec_path api_path_sets(api_vec_vec_path keys);
API_MUST_USE api_vec_vec_tuple_path_u32 api_path_maps(api_vec_vec_tuple_path_u32 keys);
API_MUST_USE api_vec_tuple_path_u32 api_path_tree(api_vec_tuple_path_u32 keys);
API_MUST_USE api_vec_path api_path_members(api_vec_path keys);
API_MUST_USE api_vec_KeyFields api_key_fields(api_vec_KeyFields keys);
API_MUST_USE api_vec_tuple_Tagged_u32 api_tagged_map(api_vec_tuple_Tagged_u32 keys);
API_MUST_USE api_vec_Tagged api_tagged_tree(api_vec_Tagged keys);
API_MUST_USE api_vec_vec_Tagged api_tagged_keys(api_vec_vec_Tagged keys);
API_MUST_USE api_vec_TaggedOuter api_tagged_outers(api_vec_TaggedOuter keys);
API_MUST_USE api_vec_TagChoice api_tag_choices(api_vec_TagChoice keys);
API_MUST_USE api_vec_TagAlias api_tag_aliases(api_vec_TagAlias keys);
API_MUST_USE api_vec_tuple_option_Tagged_vec_Tagged api_tag_pairs(api_vec_tuple_option_Tagged_vec_Tagged keys);
API_MUST_USE api_vec_vec_u32 api_key_arrays(api_vec_vec_u32 keys);
API_MUST_USE api_vec_vec_option_vec_u32 api_key_points(api_vec_vec_option_vec_u32 keys);
API_MUST_USE api_vec_bounds_u64 api_key_limits(api_vec_bounds_u64 keys);
API_MUST_USE api_vec_vec_vec_tuple_vec_u32_path api_key_nested(api_vec_vec_vec_tuple_vec_u32_path keys);
API_MUST_USE api_vec_vec_vec_u32 api_key_trees(api_vec_vec_vec_u32 keys);
API_MUST_USE api_vec_vec_vec_u32 api_key_vectors(api_vec_vec_vec_u32 keys);
API_MUST_USE api_vec_tuple_vec_string_vec_string api_key_sequences(api_vec_tuple_vec_string_vec_string keys);
API_MUST_USE api_vec_vec_u32 api_key_blocks(api_vec_vec_u32 keys);
API_MUST_USE api_vec_tuple_Cell_u32 api_cell_map(api_vec_tuple_Cell_u32 keys);
API_MUST_USE api_vec_bytes api_key_bytes(api_vec_bytes keys);
API_MUST_USE api_vec_array_u8_4 api_key_fixed(api_vec_array_u8_4 keys);
API_MUST_USE api_vec_socket_addr api_key_sockets(api_vec_socket_addr keys);
API_MUST_USE api_vec_socket_addr_v4 api_key_sockets_v4(api_vec_socket_addr_v4 keys);
API_MUST_USE api_vec_socket_addr_v6 api_key_sockets_v6(api_vec_socket_addr_v6 keys);
API_MUST_USE api_vec_ip_addr api_key_ips(api_vec_ip_addr keys);
API_MUST_USE api_vec_range_u32 api_key_ranges(api_vec_range_u32 keys);
API_MUST_USE api_vec_bound_u64 api_key_bounds(api_vec_bound_u64 keys);
API_MUST_USE api_vec_tuple_duration_non_zero_u32_u128_i128 api_key_numbers(api_vec_tuple_duration_non_zero_u32_u128_i128 keys);
API_MUST_USE api_vec_tuple_vec_u32_option_option_u32_result_u32_string_socket_addr api_key_tuple(api_vec_tuple_vec_u32_option_option_u32_result_u32_string_socket_addr keys);
API_MUST_USE api_vec_Key api_key_handles(api_vec_Key keys, std_status *status);
API_MUST_USE api_vec_tuple_Key_u32 api_key_handle_map(api_vec_tuple_Key_u32 keys, std_status *status);
API_MUST_USE api_vec_vec_Key api_key_handle_lists(api_vec_vec_Key keys, std_status *status);
API_MUST_USE api_vec_tuple_Key_vec_u32 api_key_handle_pairs(api_vec_tuple_Key_vec_u32 keys, std_status *status);
API_MUST_USE api_vec_KeyBag api_key_bags(api_vec_KeyBag keys, std_status *status);
API_MUST_USE api_vec_KeyRef api_copy_keys(api_vec_KeyRef keys, std_status *status);
API_MUST_USE api_vec_IdKey api_id_keys(api_vec_IdKey keys, std_status *status);
API_MUST_USE api_vec_UniqueKey api_unique_keys(api_vec_UniqueKey keys, std_status *status);
API_MUST_USE api_vec_tuple_UniqueKey_u32 api_unique_map(api_vec_tuple_UniqueKey_u32 keys, std_status *status);
API_MUST_USE api_vec_vec_UniqueKey api_unique_lists(api_vec_vec_UniqueKey keys, std_status *status);
API_MUST_USE api_vec_vec_UniqueKey api_unique_trees(api_vec_vec_UniqueKey keys, std_status *status);
uint32_t api_jni_one(void);
api_option_polar_Point api_polar_point(uint32_t distance);
uint32_t api_macros_streamed(api_macros_Streams streams, uint8_t errno_);
API_MUST_USE api_clash_Any api_clash_any(std_buf type_url);
api_clash_Candidate api_clash_candidate(uint8_t at);
uint8_t api_clash_ignore(uint8_t arg0, uint8_t arg1, uint8_t arg2);
API_MUST_USE api_clash_Empty_string *api_clash_empty(void);
uint32_t api_clash_described(api_clash_Described described);
uint8_t api_clash_waited(api_clash_Source source);
uint32_t api_clash_underscored(api_clash_Underscored underscored, api_clash_Op op, api_clash_Change change);
void api_clash_underscored_next(api_clash_Underscored underscored, api_clash_Change change, api_clash_Underscored *out0, api_clash_Change *out1);
uint32_t api_clash_erased(api_clash_Eraser eraser);
API_MUST_USE api_vec_clash_Notch_ api_clash_notches(uint32_t n);
uint8_t api_clash_shifted(uint8_t at, api_clash_Shift_ shift);
uint32_t api_clash_counted(api_clash_Count_ count);
uint8_t api_clash_erase_(void);
uint8_t api_clash_erase(void);
uint32_t api_clash_lend_(const api_clash_Store *store, std_status *status);
uint32_t api_clash_lend(void);
uint32_t api_clash_run(uint8_t (*work_)(void *data), void *work_data, uint8_t work);
API_MUST_USE bool api_clash_audible(api_clash_Tone tone, api_clash_Tone *out, api_vec_clash_Tone *err);
uint32_t api_clash_nested(api_option_tuple_tuple_u8_u16_u32 a, api_option_tuple_tuple_u8_u16_u32_ b);
uint8_t api_clash_audio_encoder_finish(void);
uint8_t api_clash_audio_encoder_finish_(void);
uint32_t api_emit_from_thread(api_Log log, std_buf lines);
typedef struct api_emit_later_future api_emit_later_future;
API_MUST_USE api_emit_later_future *api_emit_later(api_Log log, std_buf lines);
API_MUST_USE std_poll api_emit_later_start(api_Log log, std_buf lines, uint32_t *out, api_emit_later_future **future);
API_MUST_USE std_poll api_emit_later_poll(api_emit_later_future *future, std_waker waker, uint32_t *out);
void api_emit_later_future_free(api_emit_later_future *future);
void api_log_released(api_Log log, std_buf line);
void api_release_logs(void);
typedef struct api_log_on_drop_future api_log_on_drop_future;
API_MUST_USE api_log_on_drop_future *api_log_on_drop(api_Log log);
API_MUST_USE std_poll api_log_on_drop_start(api_Log log, api_log_on_drop_future **future);
API_MUST_USE std_poll api_log_on_drop_poll(api_log_on_drop_future *future, std_waker waker);
void api_log_on_drop_future_free(api_log_on_drop_future *future);
typedef struct api_pend_holding_future api_pend_holding_future;
API_MUST_USE api_pend_holding_future *api_pend_holding(api_Token *token, std_status *status);
API_MUST_USE std_poll api_pend_holding_start(api_Token *token, api_pend_holding_future **future, std_status *status);
API_MUST_USE std_poll api_pend_holding_poll(api_pend_holding_future *future, std_waker waker);
void api_pend_holding_future_free(api_pend_holding_future *future);
API_MUST_USE std_waker api_log_waker(api_Log log);
void api_hook(void (*f)(void *data), void *f_data, void (*f_free)(void *data));
void api_unhook(void);
#ifdef __cplusplus
}
#endif
#endif
#ifndef API_H_CRATE_CORE
#define API_H_CRATE_CORE
#ifdef __cplusplus
extern "C" {
#endif
bool api_IoErrorKind_eq(const api_IoErrorKind *a, const api_IoErrorKind *b);
uint64_t api_IoErrorKind_hash(const api_IoErrorKind *self);
int8_t api_IoErrorKind_partial_cmp(const api_IoErrorKind *a, const api_IoErrorKind *b);
int8_t api_IoErrorKind_cmp(const api_IoErrorKind *a, const api_IoErrorKind *b);
API_MUST_USE std_buf api_IoErrorKind_to_string(const api_IoErrorKind *self);
API_MUST_USE std_buf api_IoErrorKind_debug(const api_IoErrorKind *self);
void api_IoError_free(api_IoError *self);
void api_IoError_drop(api_IoError *self, std_status *status);
static inline api_IoError_ref api_IoError_as_ref(const api_IoError *self) {
	api_IoError_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_IoError_mut api_IoError_as_mut(api_IoError *self) {
	api_IoError_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE std_buf api_IoError_to_string(const api_IoError *self, std_status *status);
API_MUST_USE std_buf api_IoError_debug(const api_IoError *self, std_status *status);
API_MUST_USE std_buf api_IoError_to_string_ref(api_IoError_ref self, std_status *status);
API_MUST_USE std_buf api_IoError_debug_ref(api_IoError_ref self, std_status *status);
api_IoErrorKind api_IoError_kind(const api_IoError *self, std_status *status);
api_IoErrorKind api_IoError_kind_ref(api_IoError_ref self, std_status *status);
api_option_i32 api_IoError_raw_os_error(const api_IoError *self, std_status *status);
api_option_i32 api_IoError_raw_os_error_ref(api_IoError_ref self, std_status *status);
void api_std_num_ParseIntError_free(api_std_num_ParseIntError *self);
void api_std_num_ParseIntError_drop(api_std_num_ParseIntError *self, std_status *status);
#ifdef __cplusplus
}
#endif
#endif
#ifndef API_H_CRATE_DEP
#define API_H_CRATE_DEP
#ifdef __cplusplus
extern "C" {
#endif
void api_Size_free(api_Size *self);
bool api_Size_eq(const api_Size *a, const api_Size *b);
API_MUST_USE std_buf api_Size_debug(const api_Size *self);
void api_Area_free(api_Area *self);
bool api_Area_borrowed(const api_Area *self);
static inline api_Area_ref api_Area_as_ref(const api_Area *self) {
	api_Area_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Area_mut api_Area_as_mut(api_Area *self) {
	api_Area_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Area *api_Area_clone(const api_Area *self, std_status *status);
API_MUST_USE std_buf api_Area_debug(const api_Area *self, std_status *status);
API_MUST_USE api_Area *api_Area_clone_ref(api_Area_ref self, std_status *status);
API_MUST_USE std_buf api_Area_debug_ref(api_Area_ref self, std_status *status);
API_MUST_USE api_Area *api_Area_new(api_Size size);
api_Size api_Area_size(const api_Area *self, std_status *status);
api_Size api_Area_size_ref(api_Area_ref self, std_status *status);
uint64_t api_Area_pixels(const api_Area *self, std_status *status);
uint64_t api_Area_pixels_ref(api_Area_ref self, std_status *status);
uint64_t api_Area_scaled_Point(const api_Area *self, api_Point by, std_status *status);
uint64_t api_Area_scaled_Point_ref(api_Area_ref self, api_Point by, std_status *status);
#ifdef __cplusplus
}
#endif
#endif
#ifndef API_H_CRATE_SERDEJSON
#define API_H_CRATE_SERDEJSON
#ifdef __cplusplus
extern "C" {
#endif
void api_Json_free(api_Json *self);
void api_Json_drop(api_Json *self, std_status *status);
static inline api_Json_ref api_Json_as_ref(const api_Json *self) {
	api_Json_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Json_mut api_Json_as_mut(api_Json *self) {
	api_Json_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE bool api_Json_parse(std_buf input, api_Json **out, std_buf *err);
API_MUST_USE bool api_Json_parse_ref(api_str_arg input, api_Json **out, std_buf *err, std_status *status);
API_MUST_USE std_buf api_Json_to_text(const api_Json *self, std_status *status);
API_MUST_USE std_buf api_Json_to_text_ref(api_Json_ref self, std_status *status);
#ifdef __cplusplus
}
#endif
#endif
#ifndef API_H_CRATE_STD_
#define API_H_CRATE_STD_
#ifdef __cplusplus
extern "C" {
#endif
void api_Instant_free(api_Instant *self);
bool api_Instant_borrowed(const api_Instant *self);
API_MUST_USE api_Instant *api_Instant_clone(const api_Instant *self, std_status *status);
bool api_Instant_eq(const api_Instant *a, const api_Instant *b, std_status *status);
uint64_t api_Instant_hash(const api_Instant *self, std_status *status);
int8_t api_Instant_partial_cmp(const api_Instant *a, const api_Instant *b, std_status *status);
int8_t api_Instant_cmp(const api_Instant *a, const api_Instant *b, std_status *status);
API_MUST_USE std_buf api_Instant_debug(const api_Instant *self, std_status *status);
#ifdef __cplusplus
}
#endif
#endif
#ifndef API_H_CRATE_TLS
#define API_H_CRATE_TLS
#ifdef __cplusplus
extern "C" {
#endif
void api_tls_policy_Lifetime_free(api_tls_policy_Lifetime *self);
bool api_tls_policy_Lifetime_eq(const api_tls_policy_Lifetime *a, const api_tls_policy_Lifetime *b);
API_MUST_USE std_buf api_tls_policy_Lifetime_debug(const api_tls_policy_Lifetime *self);
void api_tls_Session_free(api_tls_Session *self);
static inline api_tls_Session_ref api_tls_Session_as_ref(const api_tls_Session *self) {
	api_tls_Session_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_tls_Session_mut api_tls_Session_as_mut(api_tls_Session *self) {
	api_tls_Session_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE std_buf api_tls_Session_alpn(const api_tls_Session *self, std_status *status);
API_MUST_USE std_buf api_tls_Session_alpn_ref(api_tls_Session_ref self, std_status *status);
api_tls_policy_Lifetime api_tls_Session_lifetime(const api_tls_Session *self, std_status *status);
api_tls_policy_Lifetime api_tls_Session_lifetime_ref(api_tls_Session_ref self, std_status *status);
void api_tls_Config_free(api_tls_Config *self);
void api_tls_Config_drop(api_tls_Config *self, std_status *status);
bool api_tls_Config_borrowed(const api_tls_Config *self);
API_MUST_USE api_tls_Config *api_tls_Config_clone(const api_tls_Config *self, std_status *status);
void api_tls_Cert_free(api_tls_Cert *self);
void api_tls_Cert_drop(api_tls_Cert *self, std_status *status);
void api_tls_Resolver_free(api_tls_Resolver *self);
void api_tls_Resolver_drop(api_tls_Resolver *self, std_status *status);
bool api_tls_Resolver_borrowed(const api_tls_Resolver *self);
API_MUST_USE api_tls_Resolver *api_tls_Resolver_clone(const api_tls_Resolver *self, std_status *status);
void api_tls_Codec_free(api_tls_Codec *self);
void api_tls_Codec_drop(api_tls_Codec *self, std_status *status);
#ifdef __cplusplus
}
#endif
#endif
#ifndef API_H_CRATE_TRACINGCORE
#define API_H_CRATE_TRACINGCORE
#ifdef __cplusplus
extern "C" {
#endif
bool api_Level_eq(const api_Level *a, const api_Level *b);
uint64_t api_Level_hash(const api_Level *self);
int8_t api_Level_partial_cmp(const api_Level *a, const api_Level *b);
int8_t api_Level_cmp(const api_Level *a, const api_Level *b);
API_MUST_USE std_buf api_Level_to_string(const api_Level *self);
#ifdef __cplusplus
}
#endif
#endif
#ifndef API_H_CRATE_URL
#define API_H_CRATE_URL
#ifdef __cplusplus
extern "C" {
#endif
void api_Url_free(api_Url *self);
void api_Url_drop(api_Url *self, std_status *status);
bool api_Url_borrowed(const api_Url *self);
static inline api_Url_ref api_Url_as_ref(const api_Url *self) {
	api_Url_ref borrowed = { { self, 0, NULL, 0 } };
	return borrowed;
}
static inline api_Url_mut api_Url_as_mut(api_Url *self) {
	api_Url_mut borrowed = { { { self, 0, NULL, 1 } } };
	return borrowed;
}
API_MUST_USE api_Url *api_Url_clone(const api_Url *self, std_status *status);
bool api_Url_eq(const api_Url *a, const api_Url *b, std_status *status);
uint64_t api_Url_hash(const api_Url *self, std_status *status);
int8_t api_Url_partial_cmp(const api_Url *a, const api_Url *b, std_status *status);
int8_t api_Url_cmp(const api_Url *a, const api_Url *b, std_status *status);
API_MUST_USE std_buf api_Url_to_string(const api_Url *self, std_status *status);
API_MUST_USE std_buf api_Url_debug(const api_Url *self, std_status *status);
API_MUST_USE api_Url *api_Url_clone_ref(api_Url_ref self, std_status *status);
bool api_Url_eq_ref(api_Url_ref a, api_Url_ref b, std_status *status);
uint64_t api_Url_hash_ref(api_Url_ref self, std_status *status);
int8_t api_Url_partial_cmp_ref(api_Url_ref a, api_Url_ref b, std_status *status);
int8_t api_Url_cmp_ref(api_Url_ref a, api_Url_ref b, std_status *status);
API_MUST_USE std_buf api_Url_to_string_ref(api_Url_ref self, std_status *status);
API_MUST_USE std_buf api_Url_debug_ref(api_Url_ref self, std_status *status);
API_MUST_USE bool api_Url_parse(std_buf input, api_Url **out, std_buf *err);
API_MUST_USE bool api_Url_parse_ref(api_str_arg input, api_Url **out, std_buf *err, std_status *status);
#ifdef __cplusplus
}
#endif
#endif
#ifdef __cplusplus
}
#endif
#endif

/* rust2/std.h */
#ifndef RUST2_STD_H_
#define RUST2_STD_H_
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
#define STD_ABI 2
typedef struct std_buf {
	const uint8_t *ptr;
	size_t len;
	void *owner;
} std_buf;
typedef struct std_static_str {
	const uint8_t *ptr;
	size_t len;
	void *reserved;
} std_static_str;
typedef struct std_static_bytes {
	const uint8_t *ptr;
	size_t len;
	void *reserved;
} std_static_bytes;
typedef struct std_vtable {
	uint32_t abi;
	void (*free)(void *owner);
	void *(*share)(void *owner);
	std_buf (*view)(void *owner);
} std_vtable;
typedef struct std_u128 {
	uint64_t lo;
	uint64_t hi;
} std_u128;
typedef struct std_duration {
	uint64_t secs;
	uint32_t nanos;
} std_duration;
typedef struct std_ipv4_addr {
	uint8_t octets[4];
} std_ipv4_addr;
typedef struct std_ipv6_addr {
	uint8_t octets[16];
} std_ipv6_addr;
typedef struct std_ip_addr {
	bool v6;
	union {
		std_ipv4_addr v4;
		std_ipv6_addr v6;
	} ip;
} std_ip_addr;
typedef struct std_socket_addr_v4 {
	std_ipv4_addr ip;
	uint16_t port;
} std_socket_addr_v4;
typedef struct std_socket_addr_v6 {
	std_ipv6_addr ip;
	uint16_t port;
	uint32_t flowinfo;
	uint32_t scope_id;
} std_socket_addr_v6;
typedef struct std_socket_addr {
	bool v6;
	union {
		std_socket_addr_v4 v4;
		std_socket_addr_v6 v6;
	} addr;
} std_socket_addr;
typedef enum std_bound {
	STD_BOUND_UNBOUNDED = 0,
	STD_BOUND_INCLUDED = 1,
	STD_BOUND_EXCLUDED = 2,
} std_bound;
typedef int32_t std_status;
enum {
	STD_STATUS_MOVED = 1,
	STD_STATUS_EXCLUSIVE = 2,
	STD_STATUS_BORROWED = 3,
	STD_STATUS_THREAD = 4,
	STD_STATUS_LENT = 5,
	STD_STATUS_OUTLIVED = 6,
	STD_STATUS_NOT_SEND = 7,
};
typedef struct std_ref {
	const void *ptr;
	size_t len;
	const void *node;
	uint64_t epoch_and_kind;
} std_ref;
typedef struct std_bytes_ref {
	std_ref raw;
} std_bytes_ref;
typedef struct std_str_ref {
	std_bytes_ref bytes;
} std_str_ref;
typedef struct std_bytes_mut {
	std_bytes_ref shared;
} std_bytes_mut;
typedef struct std_str_mut {
	std_str_ref shared;
} std_str_mut;
typedef struct std_waker {
	void (*wake)(void *data);
	void (*drop)(void *data);
	void *data;
} std_waker;
typedef struct std_foreign_future {
	bool (*poll)(void *data, std_waker waker);
	void (*free)(void *data);
	void *data;
} std_foreign_future;
typedef struct std_foreign_reader {
	bool (*read)(void *data, uint8_t *buf, size_t len, size_t *n, std_buf *err);
	bool (*seek)(void *data, int whence, int64_t offset, uint64_t *position, std_buf *err);
	void *data;
} std_foreign_reader;
typedef enum std_poll {
	STD_POLL_PENDING = 0,
	STD_POLL_READY = 1,
	STD_POLL_ERROR = 2,
} std_poll;
#ifdef __cplusplus
}
#endif
#endif
