#![cfg_attr(not(feature = "std"), no_std)]

pub use pallet::*;

#[frame_support::pallet]
pub mod pallet {
    use frame_support::pallet_prelude::*;
    use frame_system::pallet_prelude::*;

    #[pallet::pallet]
    pub struct Pallet<T>(_);

    #[pallet::config]
    pub trait Config: frame_system::Config {
        type RuntimeEvent: From<Event<Self>> + IsType<<Self as frame_system::Config>::RuntimeEvent>;
    }

    #[pallet::storage]
    #[pallet::getter(fn content_count)]
    pub type ContentCount<T> = StorageValue<_, u64, ValueQuery>;

    #[pallet::storage]
    #[pallet::getter(fn content_by_id)]
    pub type ContentStore<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        [u8; 32],
        T::AccountId,
    >;

    #[pallet::event]
    #[pallet::generate_deposit(pub(super) fn deposit_event)]
    pub enum Event<T: Config> {
        ContentStored {
            content_id: [u8; 32],
            owner: T::AccountId,
        },
    }

    #[pallet::error]
    pub enum Error<T> {
        ContentAlreadyExists,
        ContentNotFound,
    }

    #[pallet::call]
    impl<T: Config> Pallet<T> {
        #[pallet::call_index(0)]
        #[pallet::weight(10_000)]
        pub fn store_content(
            origin: OriginFor<T>,
            content_hash: [u8; 32],
        ) -> DispatchResult {
            let who = ensure_signed(origin)?;

            let content_id = sp_io::hashing::blake2_256(&content_hash);

            ensure!(
                !ContentStore::<T>::contains_key(content_id),
                Error::<T>::ContentAlreadyExists
            );

            ContentStore::<T>::insert(content_id, who.clone());
            
            let count = ContentCount::<T>::get();
            ContentCount::<T>::put(count + 1);

            Self::deposit_event(Event::ContentStored {
                content_id,
                owner: who,
            });

            Ok(())
        }

        #[pallet::call_index(1)]
        #[pallet::weight(10_000)]
        pub fn retrieve_content(
            origin: OriginFor<T>,
            content_id: [u8; 32],
        ) -> DispatchResult {
            let who = ensure_signed(origin)?;

            ensure!(
                ContentStore::<T>::contains_key(content_id),
                Error::<T>::ContentNotFound
            );

            Ok(())
        }
    }
}
